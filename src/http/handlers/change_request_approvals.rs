use laravel::model::create;
use laravel::prelude::*;

use crate::models::{
    Build, BuildStatus, ChangeRequest, ChangeRequestApproval, ChangeRequestState, RepositoryPolicy, User,
};
use crate::support;

/// A person approves the change at its current tip: evidence they read the
/// case file, and one of the two ways a declared review is satisfied. The
/// approval names the commit, so a later commit makes it stale; the author
/// cannot approve their own change.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(support::refused("this change request has already been decided").into());
    }

    if user.id == change_request.user_id {
        return Err(support::refused(
            "the author cannot approve their own change — ask another write member to read it",
        )
        .into());
    }

    let Some(tip) = support::head_sha(repository.id, &change_request.head_branch).await? else {
        return Err(support::refused("the change branch is gone; close this change request").into());
    };

    let passing = Build::query()
        .filter(
            Build::repository_id.eq(repository.id)
                & Build::branch.eq(&change_request.head_branch)
                & Build::status.eq(BuildStatus::Succeeded),
        )
        .order_by(Build::id.desc())
        .first()
        .await?;

    if passing.as_ref().is_none_or(|firing| firing.sha != tip) {
        return Err(support::refused("wait for the checks to pass at the current tip before approving").into());
    }

    let already = ChangeRequestApproval::query()
        .filter(
            ChangeRequestApproval::change_request_id.eq(change_request.id) & ChangeRequestApproval::user_id.eq(user.id),
        )
        .count()
        .await?;

    if already > 0 {
        return Err(support::refused("you already approved this change request").into());
    }

    create!(ChangeRequestApproval {
        change_request: &change_request,
        person: &*user,
        sha: Some(tip.clone()),
    })
    .await?;

    crate::actions::record_journey(
        &repository,
        "change_request.approved",
        &format!(
            "{} approved change request #{} at {}",
            user.name,
            change_request.number,
            &tip[..7.min(tip.len())]
        ),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}
