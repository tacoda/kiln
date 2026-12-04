use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAgentPlugin {
    #[validate(required, max_length(512))]
    source: String,
}

/// Installs an agent plugin from a git URL or a local directory; the package
/// name and version come from its `kiln.agent-plugin.json`.
pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewAgentPlugin>) -> laravel::Result<Redirect> {
    actions::install_agent_plugin(&user, &input.source).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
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
