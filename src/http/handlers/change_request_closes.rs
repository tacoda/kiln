use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ChangeRequest, ChangeRequestState, RepositoryPolicy, User};
use crate::support;

/// Closes a change request without landing it: the worktree and branch are
/// removed, the request is marked closed, and the decision is on the record.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(support::refused("this change request has already been decided").into());
    }

    support::remove_worktree(repository.id, change_request.id).await?;
    let _ = support::delete_branch(repository.id, &change_request.head_branch).await;

    let mut change_request = change_request;

    update!(change_request {
        state: ChangeRequestState::Closed,
    })
    .await?;

    crate::actions::record_journey(
        &repository,
        "change_request.closed",
        &format!("closed change request #{} without landing", change_request.number),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}
