use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{ChangeRequest, RepositoryPolicy, User};
use crate::support;

/// The change request's floor plan: the code as rooms and routes.
pub async fn show(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Page> {
    let repository = change_request.repository().first_or_fail().await?;
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let plan = support::code_plan(&change_request).await?;

    Ok(inertia::render(
        "ChangeRequests/Plan",
        props! {
            change_request,
            repository,
            plan,
        },
    ))
}
