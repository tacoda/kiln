use laravel::model::create;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::{change_requests, issues};
use crate::models::{ChangeRequest, Issue, IssueComment, RepositoryPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewIssueComment {
    #[validate(required)]
    body: String,
}

pub async fn store(
    user: Authenticated<User>,
    issue: Issue,
    Valid(input): Valid<NewIssueComment>,
) -> laravel::Result<Redirect> {
    let repository = issue.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let comment = create!(IssueComment {
        issue: &issue,
        author: &*user,
        body: &input.body,
    })
    .await?;

    actions::record_event(
        &repository,
        "issue.commented",
        &format!("{} commented on issue #{}", user.name, issue.number),
        actions::EventTargets {
            issue: Some(&issue),
            ..Default::default()
        },
        Some(&user),
    )
    .await?;

    let _ = comment;

    Ok(redirect!(issues::show, &issue))
}

/// Adds a comment to a change request's discussion — the same discussion the
/// linked issue uses, shown together on the request's page.
pub async fn store_on_change_request(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<NewIssueComment>,
) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    create!(IssueComment {
        change_request_id: Some(change_request.id),
        author: &*user,
        body: &input.body,
    })
    .await?;

    actions::record_journey(
        &repository,
        "discussion.comment",
        &format!("{} commented on change request #{}", user.name, change_request.number),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(change_requests::show, &change_request))
}
