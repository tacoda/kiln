use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::models::{
    AgentRun, Build, ChangeRequest, ChangeRequestApproval, ChangeRequestState, Repository, RepositoryPolicy, User,
};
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

    // The landed change requests of this repository, by their landing commit,
    // so each listed commit can badge the request that landed it.
    let landed = landed_change_requests(repository.id, 200).await?;

    let mut by_merge_sha: std::collections::HashMap<String, serde_json::Value> = std::collections::HashMap::new();

    for request in &landed {
        if let Some(sha) = &request.merge_commit_sha {
            by_merge_sha.insert(
                sha.clone(),
                json!({
                    "id": request.id,
                    "number": request.number,
                    "url": format!("/change-requests/{}", request.id),
                }),
            );
        }
    }

    let commits: Vec<serde_json::Value> = commits
        .into_iter()
        .map(|commit| {
            let mut value = serde_json::to_value(&commit).map_err(|error| laravel::Error::msg(error.to_string()))?;
            value["change_request"] = by_merge_sha
                .get(&commit.sha)
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            Ok(value)
        })
        .collect::<laravel::Result<Vec<_>>>()?;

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

    let trace = commit_trace(&repository, &commit.sha).await?;

    Ok(inertia::render(
        "Commits/Show",
        props! {
            repository,
            commit,
            diff,
            is_merge,
            trace,
        },
    ))
}

/// The merged change requests of a repository whose landing commit is set,
/// newest first, capped at `limit` so the trace never walks all history.
async fn landed_change_requests(repository_id: u64, limit: u64) -> laravel::Result<Vec<ChangeRequest>> {
    ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.eq(repository_id)
                & ChangeRequest::state.eq(ChangeRequestState::Merged)
                & ChangeRequest::merge_commit_sha.is_not_null(),
        )
        .order_by(ChangeRequest::id.desc())
        .limit(limit)
        .get()
        .await
}

/// The trace of one commit: the change request whose landing commit
/// (`merge_commit_sha`, the fast-forward tip) is this commit, with the review
/// evidence and agent sessions on that request. `linked: false` when no
/// landed request carries the commit, which the page states honestly for
/// initial, imported, or direct commits.
async fn commit_trace(repository: &Repository, sha: &str) -> laravel::Result<serde_json::Value> {
    let request = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.eq(repository.id)
                & ChangeRequest::state.eq(ChangeRequestState::Merged)
                & ChangeRequest::merge_commit_sha.eq(sha),
        )
        .first()
        .await?;

    let Some(request) = request else {
        return Ok(json!({ "linked": false }));
    };

    let role = "landing commit";

    let approvals = ChangeRequestApproval::query()
        .filter(ChangeRequestApproval::change_request_id.eq(request.id))
        .order_by(ChangeRequestApproval::id.asc())
        .with(ChangeRequestApproval::person)
        .get()
        .await?;

    let agent_runs = AgentRun::query()
        .filter(AgentRun::change_request_id.eq(request.id))
        .order_by(AgentRun::id.desc())
        .with(AgentRun::user)
        .get()
        .await?;

    let merge_sha = request.merge_commit_sha.clone().unwrap_or_default();

    let firing = Build::query()
        .filter(
            Build::repository_id.eq(repository.id) & Build::branch.eq(&request.head_branch) & Build::sha.eq(&merge_sha),
        )
        .order_by(Build::id.desc())
        .first()
        .await?;

    let approvals = serde_json::to_value(&approvals).map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(json!({
        "linked": true,
        "role": role,
        "change_request": {
            "id": request.id,
            "number": request.number,
            "title": request.title,
            "state": request.state,
            "merged_at": request.merged_at,
            "url": format!("/change-requests/{}", request.id),
        },
        "firing": match &firing {
            Some(build) => json!({
                "id": build.id,
                "status": build.status,
                "url": format!("/builds/{}", build.id),
            }),
            None => serde_json::Value::Null,
        },
        "approvals": approvals,
        "agent_runs": agent_runs
            .iter()
            .map(|run| {
                json!({
                    "id": run.id,
                    "model": run.model,
                    "status": run.status,
                    "started_at": run.started_at,
                    "url": format!("/agent-runs/{}", run.id),
                })
            })
            .collect::<Vec<_>>(),
    }))
}
