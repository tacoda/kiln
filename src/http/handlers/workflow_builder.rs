use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde::Deserialize;

use crate::models::{Repository, RepositoryPolicy, User};
use crate::support;
use crate::workflows::definition;

/// The workflow builder: a form that writes a `.kiln/workflows/*.toml` file
/// through a change request, so the TOML stays the source of truth and the
/// change lands with evidence.
pub async fn new(user: Authenticated<User>, repository: Repository) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::write, &repository).await?;

    let can_admin = user.can(RepositoryPolicy::admin, &repository).await?;

    Ok(inertia::render("Workflows/New", props! { repository, can_admin }))
}

/// The wildcard route parameter carrying a workflow file path, slashes
/// included.
#[derive(Deserialize)]
pub struct WorkflowPathParams {
    pub path: String,
}

/// The only paths the builder writes: `.kiln/workflows/<safe-name>.toml`.
/// Anything else — traversal, other directories, unsafe filenames — is
/// refused before git or the worktree run.
pub fn validate_workflow_path(path: &str) -> laravel::Result<()> {
    let prefix = ".kiln/workflows/";
    let stem = path
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(".toml"))
        .filter(|stem| !stem.is_empty());

    let safe = stem.is_some_and(|stem| {
        stem.chars()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
            && stem
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    });

    if safe {
        Ok(())
    } else {
        Err(support::refused(format!(
            "{path:?} isn't a workflow file — only .kiln/workflows/<name>.toml with a safe filename (lowercase letters, digits, dashes) is accepted"
        ))
        .into())
    }
}

/// The workflow's file name without directory or extension.
pub fn workflow_stem(path: &str) -> &str {
    path.strip_prefix(".kiln/workflows/")
        .and_then(|rest| rest.strip_suffix(".toml"))
        .unwrap_or(path)
}

/// The builder for an existing workflow: the file on the default branch is
/// read and parsed, and the page is prefilled from the parsed model — or
/// opens in raw mode when the file doesn't parse or holds a shape the
/// structured form can't represent.
pub async fn edit(
    user: Authenticated<User>,
    repository: Repository,
    Params(params): Params<WorkflowPathParams>,
) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let can_admin = user.can(RepositoryPolicy::admin, &repository).await?;

    validate_workflow_path(&params.path)?;

    let default_branch = support::default_branch(repository.id).await?;

    let files = support::workflow_files(repository.id, &default_branch).await?;

    let Some((_, text)) = files.iter().find(|(path, _)| path == &params.path) else {
        return Err(laravel::abort(404));
    };

    let name = workflow_stem(&params.path).to_owned();

    match definition::parse(&params.path, text) {
        Ok(workflow) => {
            let model = serde_json::to_value(&workflow)?;
            let unrepresentable = workflow.form_unrepresentable();

            Ok(inertia::render(
                "Workflows/Edit",
                props! {
                    repository,
                    can_admin,
                    path => params.path,
                    name,
                    raw => text.clone(),
                    workflow => model,
                    unrepresentable,
                    parse_error => None::<String>,
                },
            ))
        }
        Err(error) => Ok(inertia::render(
            "Workflows/Edit",
            props! {
                repository,
                can_admin,
                path => params.path,
                name,
                raw => text.clone(),
                workflow => serde_json::Value::Null,
                unrepresentable => None::<String>,
                parse_error => Some(error.to_string()),
            },
        )),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewWorkflow {
    /// The file name for a new workflow; empty when `path` names an
    /// existing file to edit.
    #[validate(max_length(120), regex(r"\A[a-z0-9][a-z0-9-]*\z"))]
    name: Option<String>,
    /// The exact workflow path for an edit; empty when creating from `name`.
    #[validate(max_length(200))]
    path: Option<String>,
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

    let name = match (input.name.as_deref(), input.path.as_deref()) {
        (Some(name), None) => name.to_owned(),
        (None, Some(path)) => {
            validate_workflow_path(path)?;
            workflow_stem(path).to_owned()
        }
        (Some(_), Some(_)) => {
            return Err(support::refused(
                "send either a name for a new workflow or a path for an existing one, not both",
            )
            .into());
        }
        (None, None) => {
            return Err(support::refused("a name for a new workflow or a path for an existing one is required").into());
        }
    };

    let path = format!(".kiln/workflows/{name}.toml");

    definition::parse(&path, &input.toml).map_err(|error| support::refused(error.to_string()))?;

    let (_, build_id) = crate::actions::create_workflow(&repository, &user, &name, &input.toml).await?;

    Ok(redirect!(crate::http::handlers::builds::show, &build_id))
}
