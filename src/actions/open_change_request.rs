use laravel::db;
use laravel::model::create;

use crate::models::{ChangeRequest, ChangeRequestState, Issue, Repository, User};
use crate::support;
use crate::support::refused;

/// Opens a change request on a repository with the default base branch (the
/// repository's default branch) and a new `change/{number}` head branch cut
/// from it. See [`open_change_request_with_branches`] for the general form.
pub async fn open_change_request(
    repository: &Repository,
    author: &User,
    title: &str,
    body: &Option<String>,
    issue: Option<&Issue>,
) -> laravel::Result<ChangeRequest> {
    open_change_request_with_branches(repository, author, title, body, issue, None, None).await
}

/// Opens a change request on a chosen base branch with either a new head
/// branch (default naming `change/{number}`, cut from the base) or an
/// existing branch as the head.
///
/// `base_branch` defaults to the repository's default branch and must
/// exist. `head_branch`, when given, must exist and differ from the base;
/// at most one open change request may use a head branch, so a duplicate
/// returns the existing request (the caller links to it). The worktree is
/// attached to the head branch, with the same atomic cleanup on failure;
/// a branch already checked out in another worktree is refused clearly.
pub async fn open_change_request_with_branches(
    repository: &Repository,
    author: &User,
    title: &str,
    body: &Option<String>,
    issue: Option<&Issue>,
    base_branch: Option<&str>,
    head_branch: Option<&str>,
) -> laravel::Result<ChangeRequest> {
    let default_branch = support::default_branch(repository.id).await?;

    let base_branch = base_branch.unwrap_or(&default_branch).to_owned();

    if !support::branch_exists(repository.id, &base_branch).await? {
        return Err(refused(format!(
            "the base branch '{base_branch}' does not exist — pick an existing branch"
        ))
        .into());
    }

    if let Some(head) = head_branch {
        if head == base_branch {
            return Err(refused("the base and head branch must be different branches").into());
        }

        if !support::branch_exists(repository.id, head).await? {
            return Err(refused(format!("the branch '{head}' does not exist — it may have been deleted")).into());
        }

        // At most one open change request per head branch: a duplicate links
        // to the existing request instead of opening a second one.
        if let Some(existing) = ChangeRequest::query()
            .filter(
                ChangeRequest::repository_id.eq(repository.id)
                    & ChangeRequest::head_branch.eq(head)
                    & ChangeRequest::state.eq(ChangeRequestState::Open),
            )
            .first()
            .await?
        {
            return Ok(existing);
        }
    }

    let change_request = db::transaction(async |_| {
        let last = repository
            .change_requests()
            .order_by(ChangeRequest::number.desc())
            .first()
            .await?;

        let number = last.map_or(1, |pr| pr.number + 1);

        let head_branch = head_branch
            .map(str::to_owned)
            .unwrap_or_else(|| format!("change/{number}"));

        create!(ChangeRequest {
            repository,
            issue_id: issue.map(|issue| issue.id),
            author,
            number,
            title,
            body,
            head_branch,
            base_branch: base_branch.clone(),
            state: ChangeRequestState::Open,
        })
        .await
    })
    .await?;

    // A new head branch is cut from the chosen base, not from HEAD.
    let created_branch = head_branch.is_none();

    if created_branch
        && let Err(error) =
            support::create_change_branch(repository.id, &change_request.head_branch, &base_branch).await
    {
        // The row was committed before the branch existed; leave no zombie.
        if let Ok(doomed) = ChangeRequest::find_or_fail(change_request.id).await {
            let _ = doomed.delete().await;
        }

        return Err(error);
    }

    if let Err(error) = support::attach_worktree(repository.id, change_request.id, &change_request.head_branch).await {
        if created_branch {
            let _ = support::delete_branch(repository.id, &change_request.head_branch).await;
        }

        let _ = support::remove_worktree(repository.id, change_request.id).await;

        if let Ok(doomed) = ChangeRequest::find_or_fail(change_request.id).await {
            let _ = doomed.delete().await;
        }

        return Err(refused(format!(
            "could not attach a worktree to '{}' — is it already checked out elsewhere? ({error})",
            change_request.head_branch
        ))
        .into());
    }

    crate::actions::record_journey(
        repository,
        "change_request.opened",
        &format!(
            "change request #{} opened: {} (head '{}' onto base '{}')",
            change_request.number, change_request.title, change_request.head_branch, change_request.base_branch
        ),
        Some(&change_request),
        None,
        None,
        Some(author),
    )
    .await?;

    Ok(change_request)
}

/// Opens a change request on an existing branch as the head, based on the
/// repository's default branch (or `base_branch` when given), with the
/// worktree attached to the branch. If an open request already uses the
/// branch, returns that one instead.
pub async fn open_change_request_on_branch(
    repository: &Repository,
    author: &User,
    branch: &str,
    title: &str,
    body: &Option<String>,
    base_branch: Option<&str>,
) -> laravel::Result<ChangeRequest> {
    open_change_request_with_branches(repository, author, title, body, None, base_branch, Some(branch)).await
}
