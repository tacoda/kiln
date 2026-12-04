use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAgentSkill {
    #[validate(required, max_length(64))]
    name: String,
    #[validate(required, max_length(512))]
    source: String,
}

/// Installs an agent skill from a git URL or a local directory.
pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewAgentSkill>) -> laravel::Result<Redirect> {
    actions::install_agent_skill(&user, &input.name, &input.source).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RemovedAgentSkill {
    #[validate(required, max_length(64))]
    name: String,
}

/// Removes an installed agent skill and its files.
pub async fn destroy(user: Authenticated<User>, Valid(input): Valid<RemovedAgentSkill>) -> laravel::Result<Redirect> {
    actions::uninstall_agent_skill(&user, &input.name).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}
