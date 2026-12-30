use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};

use crate::config::llm::Llm;
use crate::models::{GitSourceCredential, User};
use crate::support::{self, AgentConfig, INTERNAL_TOOLS};

pub async fn show(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    // The plain token is flashed once, on the response that minted it; the
    // database only holds its SHA-256.
    let git_token: Option<String> = request.session()?.pull("git_token");

    // The test-connection result is flashed once, like the git token.
    let llm_test_ok: Option<bool> = request.session()?.pull("llm_test_ok");
    let llm_test_error: Option<String> = request.session()?.pull("llm_test_error");

    let has_git_token = user.git_token_hash.is_some();

    let agent_config = AgentConfig::for_user(user.agent_config.as_ref());

    // The stored notification preferences, or the defaults when none is
    // stored yet; each category renders as a checkbox.
    let notification_preferences = crate::actions::preferences_of(&user);

    // Hosts only — the stored tokens are never sent to the page (K4).
    let git_source_hosts = GitSourceCredential::hosts_of(&user.0).await?;

    Ok(inertia::render(
        "Settings",
        props! {
            name => &user.name,
            email => &user.email,
            notification_preferences,
            has_git_token,
            git_token,
            llm_provider => &user.llm_provider,
            llm_base_url => &user.llm_base_url,
            llm_model => &user.llm_model,
            llm_api_key_set => user.llm_api_key.is_some(),
            llm_test_ok,
            llm_test_error,
            agent_tools => &agent_config.tools,
            available_tools => INTERNAL_TOOLS,
            mcp_servers_text => agent_config.mcp_servers_text(),
            mcp_servers_with_auth => &agent_config.mcp_servers_with_auth(),
            agent_skills => &agent_config.skills,
            agent_plugins => &agent_config.plugins,
            git_source_hosts => &git_source_hosts,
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
pub struct NewNotificationPreferences {
    // Checkboxes send their key only when checked, so an absent key means
    // the category is off.
    comments_reviews: Option<bool>,
    run_results: Option<bool>,
    approvals_deploys: Option<bool>,
    agent_sessions: Option<bool>,
    repository_admin: Option<bool>,
}

/// Saves the signed-in user's notification category preferences. Every
/// category is stored explicitly, so saving once pins all five.
pub async fn store_notifications(
    user: Authenticated<User>,
    Valid(input): Valid<NewNotificationPreferences>,
) -> laravel::Result<Redirect> {
    let mut preferences = crate::support::NotificationPreferences::default();

    for category in crate::support::NotificationCategory::ALL {
        let on = match category {
            crate::support::NotificationCategory::CommentsReviews => input.comments_reviews,
            crate::support::NotificationCategory::RunResults => input.run_results,
            crate::support::NotificationCategory::ApprovalsDeploys => input.approvals_deploys,
            crate::support::NotificationCategory::AgentSessions => input.agent_sessions,
            crate::support::NotificationCategory::RepositoryAdmin => input.repository_admin,
        };
        preferences.set(category, on.unwrap_or(false));
    }

    let mut user = user.0;

    update!(user {
        notification_preferences: Some(laravel::db::Json(preferences)),
    })
    .await?;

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

/// Verifies the stored provider connection with one small safe request and
/// flashes the outcome; nothing is stored.
pub async fn test_llm(user: Authenticated<User>, llm: Section<Llm>, request: Request) -> laravel::Result<Redirect> {
    let Some(credentials) = crate::services::llm::resolve(&user.0, llm) else {
        request.session()?.flash("llm_test_ok", false);
        request.session()?.flash(
            "llm_test_error",
            "no provider connected yet — connect one first".to_owned(),
        );

        return Ok(redirect!(crate::http::handlers::settings::show));
    };

    match crate::services::llm::test_connection(&credentials).await {
        Ok(()) => {
            request.session()?.flash("llm_test_ok", true);
            request.session()?.flash("llm_test_error", "".to_owned());
        }
        Err(error) => {
            request.session()?.flash("llm_test_ok", false);
            request.session()?.flash("llm_test_error", error.to_string());
        }
    }

    Ok(redirect!(crate::http::handlers::settings::show))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewAgentConfig {
    tools: Option<Vec<String>>,
    mcp_servers: Option<String>,
    mcp_auth: Option<String>,
}

/// Saves what agents dispatched by this user may do: the enabled internal
/// tools, the external MCP servers they may call, and the per-server auth
/// those calls send. Auth values are encrypted at rest and never shown again.
pub async fn store_agents(user: Authenticated<User>, Valid(input): Valid<NewAgentConfig>) -> laravel::Result<Redirect> {
    let tools = input.tools.unwrap_or_default();

    for tool in &tools {
        if !INTERNAL_TOOLS.contains(&tool.as_str()) {
            invalid!(tools => format!("unknown tool: {tool}"));
        }
    }

    let mut mcp_servers = AgentConfig::parse_mcp_servers(input.mcp_servers.as_deref().unwrap_or(""))?;

    let mut config = AgentConfig::for_user(user.agent_config.as_ref());

    // Servers that stay listed keep their stored auth unless an auth line
    // replaces or clears it, so saving capabilities never drops auth silently.
    for server in &mut mcp_servers {
        if server.auth.is_none()
            && let Some(previous) = config.mcp_servers.iter().find(|previous| previous.name == server.name)
        {
            server.auth = previous.auth.clone();
        }
    }

    AgentConfig::parse_mcp_auth(input.mcp_auth.as_deref().unwrap_or(""), &mut mcp_servers)?;

    config.tools = tools;
    config.mcp_servers = mcp_servers;

    let mut user = user.0;

    update!(user {
        agent_config: Some(laravel::db::Json(config)),
    })
    .await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewGitSourceCredential {
    #[validate(required, max_length(255))]
    host: String,
    #[validate(required)]
    token: String,
}

/// Stores or replaces the signed-in user's credential for a bare git host
/// (K3). The token is encrypted at rest and never sent back to the page
/// (K1/K4); only the normalized host is listed.
pub async fn store_git_source_credential(
    user: Authenticated<User>,
    Valid(input): Valid<NewGitSourceCredential>,
) -> laravel::Result<Redirect> {
    let host = GitSourceCredential::normalize_host(&input.host);

    if !GitSourceCredential::is_bare_host(&host) {
        invalid!(host => "Enter a bare host such as github.com — no scheme, user:pass@, path, or spaces.");
    }

    GitSourceCredential::store(&user.0, &host, &input.token).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RemovedGitSourceCredential {
    #[validate(required, max_length(255))]
    host: String,
}

/// Deletes the signed-in user's credential for a bare host.
pub async fn destroy_git_source_credential(
    user: Authenticated<User>,
    Valid(input): Valid<RemovedGitSourceCredential>,
) -> laravel::Result<Redirect> {
    GitSourceCredential::delete_for(&user.0, &input.host).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}
