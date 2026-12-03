use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{PullRequest, PullRequestState};

mod common;

#[laravel::test]
async fn merging_a_pull_request_builds_the_base_branch(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch(&repository, "feature").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    // Abigail collaborates on the repository with write access.
    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    let pull_request = create!(PullRequest {
        repository: &repository,
        author: &author,
        number: 1,
        title: "Add the feature",
        head_branch: "feature".to_owned(),
        base_branch: "main".to_owned(),
        state: PullRequestState::Open,
    })
    .await?;

    app.post(format!("/pull-requests/{}/merges", pull_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let pull_request = PullRequest::find_or_fail(pull_request.id).await?;

    assert_eq!(pull_request.state, PullRequestState::Merged);
    assert!(pull_request.merge_commit_sha.is_some());
    assert!(pull_request.merged_at.is_some());

    // The merge itself landed a new commit on main.
    let main_sha = app::support::head_sha(repository.id, "main").await?.unwrap();

    assert_eq!(pull_request.merge_commit_sha.unwrap(), main_sha);

    Ok(())
}

#[laravel::test]
async fn conflicting_pull_requests_are_rejected(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch(&repository, "conflict-a").await?;
    common::seed_branch(&repository, "conflict-b").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    let first = create!(PullRequest {
        repository: &repository,
        author: &author,
        number: 1,
        title: "Rename to conflict-a",
        head_branch: "conflict-a".to_owned(),
        base_branch: "main".to_owned(),
        state: PullRequestState::Open,
    })
    .await?;

    app.post(format!("/pull-requests/{}/merges", first.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let second = create!(PullRequest {
        repository: &repository,
        author: &author,
        number: 2,
        title: "Rename to conflict-b",
        head_branch: "conflict-b".to_owned(),
        base_branch: "main".to_owned(),
        state: PullRequestState::Open,
    })
    .await?;

    app.post(format!("/pull-requests/{}/merges", second.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    Ok(())
}
