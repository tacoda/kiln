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

        let (forced_secret, line) = line
            .strip_prefix("secret:")
            .map(|rest| (true, rest.trim()))
            .unwrap_or((false, line));

        let Some((name, value)) = line.split_once('=') else {
            return Err(crate::support::refused(format!(
                "the variables are one KEY=value per line (prefix a line with `secret:`) — {line:?} has no '='"
            )));
        };

        let name = name.trim();
        let secret = forced_secret || Environment::looks_secret(name);

        map.insert(
            name.to_owned(),
            serde_json::json!({
                "value": value.trim(),
                "secret": secret,
            }),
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

    // The history names the environment and how many variables it holds —
    // never a value.
    let count = input
        .variables
        .as_deref()
        .map(|text| text.lines().map(str::trim).filter(|line| !line.is_empty()).count())
        .unwrap_or(0);

    if let Some(mut environment) = existing {
        laravel::model::update!(environment { variables: variables }).await?;

        crate::actions::record_journey(
            &repository,
            "environment.updated",
            &format!("{} updated environment `{}` ({count} variables)", user.name, input.name),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    } else {
        laravel::model::create!(Environment {
            repository: &repository,
            name: input.name.clone(),
            variables: variables,
        })
        .await?;

        crate::actions::record_journey(
            &repository,
            "environment.added",
            &format!("{} added environment `{}` ({count} variables)", user.name, input.name),
            None,
            None,
            None,
            Some(&user),
        )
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

    crate::actions::record_journey(
        &repository,
        "environment.removed",
        &format!("{} removed environment `{}`", user.name, input.name),
        None,
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

#[laravel::input]
#[validate(authenticated)]
pub struct EnvironmentName {
    #[validate(required, max_length(64))]
    name: String,
}
