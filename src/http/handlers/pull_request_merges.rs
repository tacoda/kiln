use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::merge_pull_request;
use crate::jobs::start_pipeline;
use crate::models::{Build, BuildStatus, PullRequest, PullRequestState, RepositoryPolicy, User};

/// Merges an open pull request, then starts a build on the base branch.
pub async fn store(
    user: Authenticated<User>,
    pull_request: PullRequest,
) -> laravel::Result<Redirect> {
    let repository = pull_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    laravel::abort_unless(pull_request.state == PullRequestState::Open, 409)?;

    let sha = merge_pull_request(&pull_request).await?;

    let mut pull_request = pull_request;

    update!(pull_request {
        state: PullRequestState::Merged,
        merge_commit_sha: sha.clone(),
        merged_at: laravel::now(),
    })
    .await?;

    let build = create!(Build {
        repository: &repository,
        branch: pull_request.base_branch.clone(),
        sha,
        status: BuildStatus::Queued,
    })
    .await?;

    start_pipeline(&build).await?;

    Ok(redirect!(crate::http::handlers::pull_requests::show, &pull_request))
}
