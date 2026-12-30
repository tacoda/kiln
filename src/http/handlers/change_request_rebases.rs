use laravel::prelude::*;

use crate::models::{ChangeRequest, ChangeRequestState, RepositoryPolicy, User};
use crate::support;

/// Rebases the change branch onto the moved base branch, then fires checks on the
/// rewritten tip: the branch is fast-forwardable again once they pass.
///
/// A conflict keeps the rebase mid-flight and routes to the files tab,
/// where the conflicts are settled — continue or abort there.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    let conflicted = support::rebase_worktree(&change_request, &user.name, &user.email).await?;

    if conflicted {
        crate::actions::record_journey(
            &repository,
            "change_request.rebase_conflict",
            &format!(
                "rebase onto {} stopped on a conflict — settling it in the files tab",
                change_request.base_branch
            ),
            Some(&change_request),
            None,
            None,
            Some(&user),
        )
        .await?;

        return Ok(Redirect::to(format!("/change-requests/{}/files", change_request.id)));
    }

    fire_and_report(&user, &change_request, &repository, "rebased onto").await
}

/// Continues the mid-flight rebase after the files tab settled its
/// conflicts. Another round may follow — the next commit can conflict too.
pub async fn continue_rebase(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    let still = support::continue_rebase_worktree(&change_request, &user.name, &user.email).await?;

    if still {
        return Ok(Redirect::to(format!("/change-requests/{}/files", change_request.id)));
    }

    fire_and_report(&user, &change_request, &repository, "rebase finished on").await
}

/// Aborts the mid-flight rebase: the branch keeps the tip it came in with.
pub async fn abort(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    support::abort_rebase_worktree(&change_request).await?;

    crate::actions::record_journey(
        &repository,
        "change_request.rebase_aborted",
        &format!(
            "aborted the rebase onto {} — the branch keeps its tip",
            change_request.base_branch
        ),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}

/// Fires checks on the rewritten tip and records the rebase with its
/// firing, the evidence the landing will cite.
async fn fire_and_report(
    user: &Authenticated<User>,
    change_request: &ChangeRequest,
    repository: &crate::models::Repository,
    said: &str,
) -> laravel::Result<Redirect> {
    let build_id = support::fire_change_checks(change_request).await?;

    crate::actions::record_journey(
        repository,
        "change_request.rebased",
        &format!(
            "{said} {} — checks firing as firing #{}",
            change_request.base_branch, build_id
        ),
        Some(change_request),
        Some(&crate::models::Build::find_or_fail(build_id).await?),
        None,
        Some(user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::builds::show, &build_id))
}
