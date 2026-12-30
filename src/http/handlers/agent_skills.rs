use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions;
use crate::models::User;
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAgentSkill {
    #[validate(required, max_length(64))]
    name: String,
    #[validate(required, max_length(512))]
    source: String,
}

/// Installs an agent skill from a git URL or a local directory.
pub async fn store(
    user: Authenticated<User>,
    Valid(input): Valid<NewAgentSkill>,
) -> laravel::Result<laravel::http::Response> {
    match actions::install_agent_skill(&user, &input.name, &input.source).await {
        Ok(_skill) => Ok(redirect!(crate::http::handlers::settings::show).into_response()),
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
pub struct RemovedAgentSkill {
    #[validate(required, max_length(64))]
    name: String,
}

/// Removes an installed agent skill and its files.
pub async fn destroy(user: Authenticated<User>, Valid(input): Valid<RemovedAgentSkill>) -> laravel::Result<Redirect> {
    actions::uninstall_agent_skill(&user, &input.name).await?;

    Ok(redirect!(crate::http::handlers::settings::show))
}
