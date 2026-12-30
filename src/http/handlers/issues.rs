use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Issue, IssueComment, IssueState, Repository, RepositoryPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewIssue {
    #[validate(required, max_length(255))]
    title: String,
    body: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdatedIssue {
    #[validate(one_of("open", "closed"))]
    state: String,
}

pub async fn index(user: Authenticated<User>, repository: Repository) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let issues = repository.issues().order_by(Issue::id.desc()).get().await?;

    Ok(inertia::render("Issues/Index", props! { repository, issues }))
}

pub async fn show(user: Authenticated<User>, issue: Issue) -> laravel::Result<Page> {
    authorize(&user, &issue).await?;

    let repository = issue.repository().first_or_fail().await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    let issue = Issue::query()
        .with(Issue::comments.with(IssueComment::author))
        .with(Issue::author)
        .with(Issue::change_requests)
        .find_or_fail(issue.id)
        .await?;

    Ok(inertia::render("Issues/Show", props! { issue, can_write }))
}

pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewIssue>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let issue = db::transaction(async |_| {
        let last = repository.issues().order_by(Issue::number.desc()).first().await?;

        let number = last.map_or(1, |issue| issue.number + 1);

        create!(Issue {
            repository: &repository,
            author: &*user,
            number,
            title: &input.title,
            body: &input.body,
            state: IssueState::Open,
        })
        .await
    })
    .await?;

    crate::actions::record_event(
        &repository,
        "issue.opened",
        &format!("{} opened issue #{}: {}", user.name, issue.number, input.title),
        crate::actions::EventTargets {
            issue: Some(&issue),
            ..Default::default()
        },
        Some(&*user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::issues::show, &issue))
}

pub async fn update(
    user: Authenticated<User>,
    issue: Issue,
    Valid(input): Valid<UpdatedIssue>,
) -> laravel::Result<Redirect> {
    let repository = issue.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let state = match input.state.as_str() {
        "closed" => IssueState::Closed,
        _ => IssueState::Open,
    };

    let mut issue = issue;

    update!(issue { state: state }).await?;

    let (kind, summary) = match state {
        IssueState::Closed => ("issue.closed", format!("{} closed issue #{}", user.name, issue.number)),
        _ => (
            "issue.reopened",
            format!("{} reopened issue #{}", user.name, issue.number),
        ),
    };

    crate::actions::record_event(
        &repository,
        kind,
        &summary,
        crate::actions::EventTargets {
            issue: Some(&issue),
            ..Default::default()
        },
        Some(&*user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::issues::show, &issue))
}

async fn authorize(user: &Authenticated<User>, issue: &Issue) -> laravel::Result<()> {
    let repository = issue.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await
}
