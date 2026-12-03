use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;
use crate::support;

pub async fn show(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    // The plain token is flashed once, on the response that minted it; the
    // database only holds its SHA-256.
    let git_token: Option<String> = request.session()?.pull("git_token");

    let has_git_token = user.git_token_hash.is_some();

    Ok(inertia::render(
        "Settings",
        props! {
            name => &user.name,
            email => &user.email,
            has_git_token,
            git_token,
        },
    ))
}

/// Mints a fresh git access token, replacing any earlier one.
pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    let (token, hash) = support::issue_git_token()?;

    let mut user = user.0;

    update!(user { git_token_hash: hash }).await?;

    request.session()?.flash("git_token", token);

    Ok(redirect!(crate::http::handlers::settings::show))
}
