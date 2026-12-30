use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::models::{Repository, RepositoryPolicy, User};
use crate::support;

/// The wildcard route parameter carrying a branch name, slashes included.
#[derive(Deserialize)]
pub struct RefParams {
    #[serde(rename = "ref")]
    branch: String,
}

#[derive(Deserialize)]
pub struct ShaParams {
    sha: String,
}

/// The recent commits on a branch, newest first, with authors.
pub async fn index(
    user: Authenticated<User>,
    repository: Repository,
    Params(params): Params<RefParams>,
) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let branch = params.branch;

    if support::resolve_branch(repository.id, &branch).await?.is_none() {
        return Err(support::refused(format!(
            "the ref '{branch}' does not exist in this repository — it may have been deleted"
        ))
        .into());
    }

    let default_branch = support::default_branch(repository.id).await?;

    let commits = support::list_commits(repository.id, &branch, 50).await?;

    let branches: Vec<serde_json::Value> = support::list_branches(repository.id)
        .await?
        .iter()
        .map(|branch| {
            json!({
                "name": branch.name,
                "is_default": branch.name == default_branch,
            })
        })
        .collect();

    Ok(inertia::render(
        "Commits/Index",
        props! {
            repository,
            branch,
            default_branch,
            commits,
            branches,
        },
    ))
}

/// One commit: its metadata and the diff against its first parent (the empty
/// tree for the root commit).
pub async fn show(
    user: Authenticated<User>,
    repository: Repository,
    Params(params): Params<ShaParams>,
) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let Some(commit) = support::commit_details(repository.id, &params.sha).await? else {
        return Err(support::refused(format!(
            "the commit '{}' does not exist in this repository",
            &params.sha[..params.sha.len().min(12)]
        ))
        .into());
    };

    let diff = support::commit_diff(repository.id, &commit.sha).await?;

    let is_merge = commit.parents.len() > 1;

    Ok(inertia::render(
        "Commits/Show",
        props! {
            repository,
            commit,
            diff,
            is_merge,
        },
    ))
}
