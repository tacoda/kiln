use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Environment, Repository, RepositoryPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewEnvironment {
    #[validate(required, max_length(64), regex(r"\A[a-z][a-z0-9-]*\z"))]
    name: String,
    /// The variables, one KEY=value per line, stored encrypted.
    #[validate(max_length(4000))]
    variables: Option<String>,
}

fn parse_variables(text: Option<&str>) -> Result<String, crate::support::Refusal> {
    let mut map = serde_json::Map::new();

    for line in text.unwrap_or_default().lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let Some((name, value)) = line.split_once('=') else {
            return Err(crate::support::refused(format!(
                "the variables are one KEY=value per line — {line:?} has no '='"
            )));
        };

        map.insert(
            name.trim().to_owned(),
            serde_json::Value::String(value.trim().to_owned()),
        );
    }

    Ok(serde_json::to_string(&map).unwrap_or_default())
}

/// Upserts a deploy target: its name and its variables, encrypted as one
/// value the deploy's steps receive as ENV_*.
pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewEnvironment>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;

    let variables = parse_variables(input.variables.as_deref())?;

    let existing = Environment::query()
        .filter(Environment::repository_id.eq(repository.id) & Environment::name.eq(&input.name))
        .first()
        .await?;

    if let Some(mut environment) = existing {
        laravel::model::update!(environment { variables: variables }).await?;
    } else {
        laravel::model::create!(Environment {
            repository: &repository,
            name: input.name.clone(),
            variables: variables,
        })
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

/// Retires a deploy target: its deployments stay on the record.
pub async fn destroy(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<EnvironmentName>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;

    Environment::query()
        .filter(Environment::repository_id.eq(repository.id) & Environment::name.eq(&input.name))
        .delete()
        .await?;

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

#[laravel::input]
#[validate(authenticated)]
pub struct EnvironmentName {
    #[validate(required, max_length(64))]
    name: String,
}
