use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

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
            llm_provider => &user.llm_provider,
            llm_base_url => &user.llm_base_url,
            llm_model => &user.llm_model,
            llm_api_key_set => user.llm_api_key.is_some(),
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

#[laravel::input]
#[validate(authenticated)]
pub struct NewLlmConnection {
    #[validate(required, one_of("anthropic", "openai"))]
    provider: String,
    base_url: Option<String>,
    api_key: Option<String>,
    #[validate(max_length(255))]
    model: Option<String>,
}

/// Connects an LLM provider for agent dispatches. The key is stored
/// encrypted; leaving it out keeps the stored one.
pub async fn store_llm(user: Authenticated<User>, Valid(input): Valid<NewLlmConnection>) -> laravel::Result<Redirect> {
    let mut user = user.0;

    if input.api_key.is_none() && user.llm_api_key.is_none() {
        invalid!(api_key => "An API key is required the first time you connect a provider.");
    }

    update!(user {
        llm_provider: Some(input.provider),
        llm_base_url: input.base_url,
        llm_model: input.model,
    })
    .await?;

    if let Some(api_key) = input.api_key {
        update!(user { llm_api_key: api_key }).await?;
    }

    Ok(redirect!(crate::http::handlers::settings::show))
}
