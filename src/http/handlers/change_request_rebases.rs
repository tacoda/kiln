use laravel::prelude::*;

use crate::models::{ChangeRequest, ChangeRequestState, RepositoryPolicy, User};
use crate::support;

/// Rebases the change branch onto the moved trunk, then fires checks on the
/// rewritten tip: the branch is fast-forwardable again once they pass.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    support::rebase_worktree(&change_request).await?;

    let build_id = support::fire_change_checks(&change_request).await?;

    crate::actions::record_journey(
        &repository,
        "change_request.rebased",
        &format!(
            "rebased onto {} — checks firing as firing #{}",
            change_request.base_branch, build_id
        ),
        Some(&change_request),
        Some(&crate::models::Build::find_or_fail(build_id).await?),
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}
