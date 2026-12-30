use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Repository, RepositoryPolicy, User};
use crate::support;
use crate::workflows::definition;

/// The workflow builder: a form that writes a `.kiln/workflows/*.toml` file
/// through a change request, so the TOML stays the source of truth and the
/// change lands with evidence.
pub async fn new(user: Authenticated<User>, repository: Repository) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::write, &repository).await?;

    Ok(inertia::render("Workflows/New", props! { repository }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewWorkflow {
    #[validate(required, max_length(120), regex(r"\A[a-z0-9][a-z0-9-]*\z"))]
    name: String,
    #[validate(required, max_length(40_000))]
    toml: String,
}

pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewWorkflow>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;

    repository.ensure_writable()?;

    let path = format!(".kiln/workflows/{}.toml", input.name);

    definition::parse(&path, &input.toml).map_err(|error| support::refused(error.to_string()))?;

    let (_, build_id) = crate::actions::create_workflow(&repository, &user, &input.name, &input.toml).await?;

    Ok(redirect!(crate::http::handlers::builds::show, &build_id))
}
