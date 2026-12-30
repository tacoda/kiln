use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde::Deserialize;
use serde_json::json;

use crate::actions;
use crate::models::{Build, ChangeRequest, ChangeRequestState, Repository, RepositoryPolicy, User};
use crate::support;

/// The wildcard route parameter carrying a branch name, slashes included.
#[derive(Deserialize)]
pub struct BranchParams {
    branch: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewBranch {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(255))]
    start: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteBranch {
    /// When the branch has commits the default branch lacks, the caller must
    /// send that count back, naming how many commits will be lost.
    confirm_ahead: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewBranchChangeRequest {
    #[validate(required, max_length(255))]
    branch: String,
    #[validate(required, max_length(255))]
    title: String,
    body: Option<String>,
    /// The base branch to land into; empty means the repository's default branch.
    #[validate(max_length(255))]
    base_branch: Option<String>,
}

/// The branches tab's data: every branch with its head, progress against the
/// default branch, latest run, and change requests. Shared with the
/// repository page.
pub async fn summaries(repository: &Repository) -> laravel::Result<Vec<serde_json::Value>> {
    let default = support::default_branch(repository.id).await?;

    let mut branches = Vec::new();

    for branch in support::list_branches(repository.id).await? {
        let latest_run = Build::query()
            .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&branch.name))
            .order_by(Build::id.desc())
            .first()
            .await?;

        let change_requests = ChangeRequest::query()
            .filter(ChangeRequest::repository_id.eq(repository.id) & ChangeRequest::head_branch.eq(&branch.name))
            .order_by(ChangeRequest::id.desc())
            .get()
            .await?;

        branches.push(json!({
            "name": branch.name,
            "is_default": branch.name == default,
            "sha": branch.sha,
            "subject": branch.subject,
            "author": branch.author,
            "email": branch.email,
            "date": branch.date,
            "ahead": branch.ahead,
            "behind": branch.behind,
            "latest_run": latest_run.map(|run| json!({ "id": run.id, "status": run.status })),
            "change_requests": change_requests
                .iter()
                .map(|cr| json!({ "id": cr.id, "number": cr.number, "state": cr.state, "title": cr.title }))
                .collect::<Vec<_>>(),
        }));
    }

    Ok(branches)
}

/// The branch detail: commits, files, diff, runs, and change requests on
/// one deep-linkable page.
pub async fn show(
    user: Authenticated<User>,
    repository: Repository,
    Params(params): Params<BranchParams>,
) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let branch = params.branch;

    // A branch deleted between list and click is a clean refusal, not a 500.
    if !support::branch_exists(repository.id, &branch).await? {
        return Err(support::refused(format!(
            "the branch '{branch}' does not exist — it may have been deleted"
        ))
        .into());
    }

    let default = support::default_branch(repository.id).await?;

    let (behind, ahead) = support::ahead_behind(repository.id, &default, &branch).await?;

    let head = support::head_commit(repository.id, &branch).await?;

    let commits = support::branch_commits(repository.id, &default, &branch).await?;

    // The recent history on this ref itself, for the commits section.
    let recent_commits = support::list_commits(repository.id, &branch, 30).await?;

    let files = support::files_at_ref(repository.id, &branch).await?;

    let diff = support::branch_diff(repository.id, &default, &branch).await?;

    let runs = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&branch))
        .order_by(Build::id.desc())
        .limit(20)
        .get()
        .await?;

    let change_requests = ChangeRequest::query()
        .filter(ChangeRequest::repository_id.eq(repository.id) & ChangeRequest::head_branch.eq(&branch))
        .order_by(ChangeRequest::id.desc())
        .get()
        .await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    let clone_url = format!("{}/git/{}", laravel::config::config().app.url, repository.id);

    Ok(inertia::render(
        "Branches/Show",
        props! {
            repository,
            branch,
            is_default => branch == default,
            default,
            can_write,
            head_commit => head,
            ahead,
            behind,
            commits,
            recent_commits,
            files,
            diff,
            runs,
            change_requests,
            clone_url,
        },
    ))
}

/// Creates a branch from a start point (the default branch or any existing
/// branch or commit). Write members only.
pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewBranch>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    support::create_branch(repository.id, &input.name, &input.start).await?;

    actions::record_journey(
        &repository,
        "branch.created",
        &format!("branch '{}' created from '{}'", input.name, input.start),
        None,
        None,
        None,
        Some(&*user),
    )
    .await?;

    Ok(Redirect::to(format!(
        "/repositories/{}/branches/{}",
        repository.id, input.name
    )))
}

/// Deletes a branch with guards: the default branch is refused, an open
/// change request on it is refused, unmerged commits require an explicit
/// confirmation naming the count, and the ref delete is leased against
/// concurrent pushes. Write members only.
pub async fn destroy(
    user: Authenticated<User>,
    repository: Repository,
    Params(params): Params<BranchParams>,
    Valid(input): Valid<DeleteBranch>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let branch = params.branch;

    if !support::branch_exists(repository.id, &branch).await? {
        return Err(support::refused(format!(
            "the branch '{branch}' does not exist — it may have been deleted"
        ))
        .into());
    }

    let default = support::default_branch(repository.id).await?;

    if branch == default {
        return Err(support::refused(format!("'{branch}' is the default branch — kiln does not delete it")).into());
    }

    let open_request = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.eq(repository.id)
                & ChangeRequest::head_branch.eq(&branch)
                & ChangeRequest::state.eq(ChangeRequestState::Open),
        )
        .first()
        .await?;

    if let Some(change_request) = open_request {
        return Err(support::refused(format!(
            "change request #{} is open on '{branch}' — close or land it first",
            change_request.number
        ))
        .into());
    }

    let (.., ahead) = support::ahead_behind(repository.id, &default, &branch).await?;

    if ahead > 0 {
        let confirmed = input
            .confirm_ahead
            .as_deref()
            .and_then(|value| value.parse::<u64>().ok());

        if confirmed != Some(ahead) {
            return Err(support::refused(format!(
                "'{branch}' has {ahead} commit(s) the default branch '{default}' does not — confirm by sending that count"
            ))
            .into());
        }
    }

    // An attached worktree on the branch goes with the branch.
    let requests = ChangeRequest::query()
        .filter(ChangeRequest::repository_id.eq(repository.id) & ChangeRequest::head_branch.eq(&branch))
        .get()
        .await?;

    for change_request in &requests {
        let _ = support::remove_worktree(repository.id, change_request.id).await;
    }

    let sha = support::head_sha(repository.id, &branch).await?.unwrap_or_default();

    support::delete_branch_lease(repository.id, &branch, &sha).await?;

    actions::record_journey(
        &repository,
        "branch.deleted",
        &format!("branch '{branch}' deleted at {sha:.7}"),
        None,
        None,
        None,
        Some(&*user),
    )
    .await?;

    Ok(Redirect::to(format!("/repositories/{}?tab=branches", repository.id)))
}

/// Opens a change request with head = this branch and base = the chosen base
/// branch (the repository's default branch when empty). Write members only.
pub async fn store_change_request(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewBranchChangeRequest>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let branch = input.branch;

    if !support::branch_exists(repository.id, &branch).await? {
        return Err(support::refused(format!(
            "the branch '{branch}' does not exist — it may have been deleted"
        ))
        .into());
    }

    let base_branch = input.base_branch.as_deref().map(str::trim).filter(|b| !b.is_empty());

    let change_request =
        actions::open_change_request_on_branch(&repository, &user, &branch, &input.title, &input.body, base_branch)
            .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}
