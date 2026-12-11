use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ChangeRequest, Membership, Repository, Role, User};

mod common;

async fn reviewer(repository: &Repository) -> laravel::Result<User> {
    let reviewer = create!(User {
        name: "Reviewer",
        email: "reviewer@example.com",
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: reviewer.id,
        role: Role::Write,
    })
    .await?;

    Ok(reviewer)
}

#[laravel::test]
async fn a_persons_approval_satisfies_the_declared_review(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    // No agent reported, so the landing is refused.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    // The author cannot approve their own change.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("author cannot approve their own change");

    // Another write member reads the case file and approves.
    let reviewer = reviewer(&repository).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    // The approval is recorded as evidence on the request's history, at a commit.
    let approved =
        app::models::JourneyEvent::first_where(app::models::JourneyEvent::kind.eq("change_request.approved"))
            .await?
            .unwrap();

    assert!(
        approved.summary.contains("approved change request #1 at"),
        "{}",
        approved.summary
    );

    // The decision can land on a person's approval alone.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Merged);

    Ok(())
}

#[laravel::test]
async fn a_person_cannot_approve_twice(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = reviewer(&repository).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_status(409)
        .assert_see("you already approved");

    let approvals = app::models::ChangeRequestApproval::query()
        .filter(app::models::ChangeRequestApproval::change_request_id.eq(change_request.id))
        .count()
        .await?;

    assert_eq!(approvals, 1);

    Ok(())
}

#[laravel::test]
async fn a_new_tip_makes_an_approval_stale(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = reviewer(&repository).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    // A new commit moves the branch tip.
    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[("src/lib.rs", "pub fn changed() {}\n")],
    )
    .await?;

    let tip = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    // A firing at the new tip passes; the old approval still names the old commit.
    create!(app::models::Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip,
        status: app::models::BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("approval is for an older commit");

    Ok(())
}
