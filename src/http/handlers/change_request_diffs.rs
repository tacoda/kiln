use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{ChangeRequest, RepositoryPolicy, User};
use crate::support;

/// The diff: what this change touches, against the trunk.
pub async fn show(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Page> {
    let repository = change_request.repository().first_or_fail().await?;
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let files = support::worktree_diff(&change_request).await?;

    Ok(inertia::render(
        "ChangeRequests/Diff",
        props! {
            change_request,
            repository,
            files,
        },
    ))
}
