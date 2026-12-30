use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions;
use crate::models::User;
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAgentPlugin {
    #[validate(required, max_length(512))]
    source: String,
}

/// Installs an agent plugin from a git URL or a local directory; the package
/// name and version come from its `kiln.agent-plugin.json`.
pub async fn store(
    user: Authenticated<User>,
    Valid(input): Valid<NewAgentPlugin>,
) -> laravel::Result<laravel::http::Response> {
    match actions::install_agent_plugin(&user, &input.source).await {
        Ok(_plugin) => Ok(redirect!(crate::http::handlers::settings::show).into_response()),
        // A refused install (a failed clone) answers 409 with the sanitized
        // reason as the response body, so the refusal names the source URL
        // without credentials and carries no token or private IP (K8); every
        // other failure keeps the framework's rendering.
        Err(error) => match error.downcast_ref::<support::Refusal>() {
            Some(refusal) => Ok(laravel::http::Response::new((error.status(), refusal.to_string()))),
            None => Err(error),
        },
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct RemovedAgentPlugin {
    #[validate(required, max_length(64))]
    name: String,
}

/// Removes an installed agent plugin and its files.
pub async fn destroy(user: Authenticated<User>, Valid(input): Valid<RemovedAgentPlugin>) -> laravel::Result<Redirect> {
    actions::uninstall_agent_plugin(&user, &input.name).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}
