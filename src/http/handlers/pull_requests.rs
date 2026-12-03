use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{PullRequest, PullRequestState, Repository, RepositoryPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewPullRequest {
    #[validate(required, max_length(255))]
    title: String,
    body: Option<String>,
    #[validate(required)]
    head_branch: String,
    #[validate(required)]
    base_branch: String,
}

pub async fn index(user: Authenticated<User>, repository: Repository) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let pull_requests = repository
        .pull_requests()
        .order_by(PullRequest::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "PullRequests/Index",
        props! { repository, pull_requests },
    ))
}

pub async fn show(user: Authenticated<User>, pull_request: PullRequest) -> laravel::Result<Page> {
    authorize(user, &pull_request).await?;

    Ok(inertia::render("PullRequests/Show", props! { pull_request }))
}

pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewPullRequest>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;

    let pull_request = db::transaction(async |_| {
        let last = repository
            .pull_requests()
            .order_by(PullRequest::number.desc())
            .first()
            .await?;

        let number = last.map_or(1, |pr| pr.number + 1);

        create!(PullRequest {
            repository: &repository,
            author: &*user,
            number,
            title: &input.title,
            body: &input.body,
            head_branch: &input.head_branch,
            base_branch: &input.base_branch,
            state: PullRequestState::Open,
        })
        .await
    })
    .await?;

    Ok(redirect!(crate::http::handlers::pull_requests::show, &pull_request))
}

async fn authorize(user: Authenticated<User>, pull_request: &PullRequest) -> laravel::Result<()> {
    let repository = pull_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await
}
