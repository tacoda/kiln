use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Repository, RepositoryPolicy, User, WorkflowPause};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct PauseInput {
    #[validate(required, max_length(500))]
    path: String,
}

/// Pauses one workflow file without editing it: the pause is persisted per
/// repository + path, so push, change request, and schedule firings skip it
/// and manual runs are refused until it is resumed. Write members only,
/// and the pause lands in the repository's journey.
pub async fn pause(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<PauseInput>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    ensure_workflow_exists(&repository, &input.path).await?;

    WorkflowPause::pause(&repository, &input.path, &user).await?;

    Ok(Redirect::back())
}

/// Resumes a paused workflow file: starts are allowed again, and the resume
/// lands in the repository's journey.
pub async fn resume(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<PauseInput>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    ensure_workflow_exists(&repository, &input.path).await?;

    WorkflowPause::resume(&repository, &input.path, &user).await?;

    Ok(Redirect::back())
}

/// The path must name a workflow file on the default branch; pausing a
/// path that isn't there is refused rather than recorded as a stale row.
async fn ensure_workflow_exists(repository: &Repository, path: &str) -> laravel::Result<()> {
    let default_branch = support::default_branch(repository.id).await?;

    let files = support::workflow_files(repository.id, &default_branch).await?;

    if !files.iter().any(|(candidate, _)| candidate == path) {
        return Err(support::refused(format!("no workflow named {path} on {default_branch}")).into());
    }

    Ok(())
}
