use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::change_requests;
use crate::models::{Issue, RepositoryPolicy, User};

/// Opens a change request from an issue, with one click: the request carries
/// the issue's title and body and stays linked to it.
pub async fn store(user: Authenticated<User>, issue: Issue) -> laravel::Result<Redirect> {
    let repository = issue.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let change_request =
        actions::open_change_request(&repository, &user, &issue.title, &issue.body, Some(&issue)).await?;

    Ok(redirect!(change_requests::show, &change_request))
}
