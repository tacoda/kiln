use laravel::prelude::*;

use crate::actions::{land_change_request, mark_landed};
use crate::http::handlers::change_requests;
use crate::models::{AgentRun, AgentStatus, Build, ChangeRequest, ChangeRequestState, RepositoryPolicy, User};

/// Lands an open change request whose latest firing passed. A fast-forward
/// reuses the passing firing, so no new one is needed.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    // The plan is read while the worktree is still attached: the landing
    // itself removes it.
    let plan = crate::support::code_plan(&change_request).await?;

    let sha = land_change_request(&change_request).await?;

    let mut change_request = change_request;

    mark_landed(&mut change_request, sha.clone()).await?;

    // The landing cites its evidence: the firing it was decided on, and
    // the review runs that reported on it.
    let firing = Build::query()
        .filter(
            Build::repository_id.eq(repository.id)
                & Build::branch.eq(&change_request.head_branch)
                & Build::sha.eq(&sha),
        )
        .first()
        .await?;

    let mut evidence = match &firing {
        Some(firing) => format!(" — decided on firing #{}", firing.id),
        None => String::new(),
    };

    if let Some(firing) = &firing {
        let reviews = AgentRun::query()
            .filter(AgentRun::build_id.eq(firing.id) & AgentRun::status.eq(AgentStatus::Succeeded))
            .order_by(AgentRun::id.asc())
            .get()
            .await?;

        let cited: Vec<String> = reviews.iter().map(|run| format!("review run #{}", run.id)).collect();

        if !cited.is_empty() {
            evidence = format!("{evidence} and {}", cited.join(", "));
        }
    }

    let files = plan.changed.join(", ");

    if !files.is_empty() {
        evidence = format!("{evidence}; the plan showed {files}");
    }

    crate::actions::record_journey(
        &repository,
        "change_request.landed",
        &format!(
            "change request #{} landed on {} as {}{}",
            change_request.number,
            change_request.base_branch,
            &sha[..7.min(sha.len())],
            evidence
        ),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(change_requests::show, &change_request))
}
