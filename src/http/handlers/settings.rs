use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};

use crate::models::User;
use crate::support::{self, AgentConfig, INTERNAL_TOOLS};

pub async fn show(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    // The plain token is flashed once, on the response that minted it; the
    // database only holds its SHA-256.
    let git_token: Option<String> = request.session()?.pull("git_token");

    let has_git_token = user.git_token_hash.is_some();

    let agent_config = AgentConfig::for_user(user.agent_config.as_ref());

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
            agent_tools => &agent_config.tools,
            available_tools => INTERNAL_TOOLS,
            mcp_servers_text => agent_config.mcp_servers_text(),
            agent_skills => &agent_config.skills,
            agent_plugins => &agent_config.plugins,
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
pub struct ChangePassword {
    #[validate(required, current_password)]
    current_password: Password,
    // The same rules registration applies to NewUser.password, plus
    // confirmation (password-strength parity constraint K2).
    #[validate(required, min_length(8), confirmed)]
    password: Password,
}

/// Changes the signed-in user's password. Auth::update_password is the single
/// writer of the new hash; the password-hash fingerprint in each session then
/// revokes the user's other sessions automatically.
pub async fn update_password(auth: Auth<User>, Valid(input): Valid<ChangePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewLlmConnection {
    #[validate(required, one_of("anthropic"))]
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

#[laravel::input]
#[validate(authenticated)]
pub struct NewAgentConfig {
    tools: Option<Vec<String>>,
    mcp_servers: Option<String>,
}

/// Saves what agents dispatched by this user may do: the enabled internal
/// tools and the external MCP servers they may call.
pub async fn store_agents(user: Authenticated<User>, Valid(input): Valid<NewAgentConfig>) -> laravel::Result<Redirect> {
    let tools = input.tools.unwrap_or_default();

    for tool in &tools {
        if !INTERNAL_TOOLS.contains(&tool.as_str()) {
            invalid!(tools => format!("unknown tool: {tool}"));
        }
    }

    let mcp_servers = AgentConfig::parse_mcp_servers(input.mcp_servers.as_deref().unwrap_or(""))?;

    let mut config = AgentConfig::for_user(user.agent_config.as_ref());

    config.tools = tools;
    config.mcp_servers = mcp_servers;

    let mut user = user.0;

    update!(user {
        agent_config: Some(laravel::db::Json(config)),
    })
    .await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}
