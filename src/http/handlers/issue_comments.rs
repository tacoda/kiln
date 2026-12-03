use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::issues;
use crate::models::{Issue, IssueComment, RepositoryPolicy, User};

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

    create!(IssueComment {
        issue: &issue,
        author: &*user,
        body: &input.body,
    })
    .await?;

    Ok(redirect!(issues::show, &issue))
}
