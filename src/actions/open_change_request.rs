use laravel::db;
use laravel::model::create;

use crate::models::{ChangeRequest, ChangeRequestState, Issue, Repository, User};
use crate::support;

/// Opens a change request on a repository: numbers it, cuts its `change/{number}`
/// branch from the trunk, and attaches the worktree where commits land.
pub async fn open_change_request(
    repository: &Repository,
    author: &User,
    title: &str,
    body: &Option<String>,
    issue: Option<&Issue>,
) -> laravel::Result<ChangeRequest> {
    let base_branch = support::default_branch(repository.id).await?;

    let change_request = db::transaction(async |_| {
        let last = repository
            .change_requests()
            .order_by(ChangeRequest::number.desc())
            .first()
            .await?;

        let number = last.map_or(1, |pr| pr.number + 1);

        create!(ChangeRequest {
            repository,
            issue_id: issue.map(|issue| issue.id),
            author,
            number,
            title,
            body,
            head_branch: format!("change/{number}"),
            base_branch: base_branch.clone(),
            state: ChangeRequestState::Open,
        })
        .await
    })
    .await?;

    if let Err(error) = support::create_change_branch(repository.id, &change_request.head_branch).await {
        // The row was committed before the branch existed; leave no zombie.
        if let Ok(doomed) = ChangeRequest::find_or_fail(change_request.id).await {
            let _ = doomed.delete().await;
        }

        return Err(error);
    }

    if let Err(error) = support::attach_worktree(repository.id, change_request.id, &change_request.head_branch).await {
        let _ = support::delete_branch(repository.id, &change_request.head_branch).await;
        let _ = support::remove_worktree(repository.id, change_request.id).await;

        if let Ok(doomed) = ChangeRequest::find_or_fail(change_request.id).await {
            let _ = doomed.delete().await;
        }

        return Err(error);
    }

    crate::actions::record_journey(
        repository,
        "change_request.opened",
        &format!(
            "change request #{} opened: {}",
            change_request.number, change_request.title
        ),
        Some(&change_request),
        None,
        None,
        Some(author),
    )
    .await?;

    Ok(change_request)
}
