use laravel::testing::prelude::*;

use app::models::ChangeRequest;

mod common;

#[laravel::test]
async fn a_persons_approval_satisfies_the_declared_review(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    // No agent reported, so the landing is refused.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    // The author reads the case file and approves.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    // The approval is recorded as evidence on the request's history.
    let approved =
        app::models::JourneyEvent::first_where(app::models::JourneyEvent::kind.eq("change_request.approved"))
            .await?
            .unwrap();

    assert!(
        approved.summary.contains("approved change request #1"),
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
    let (_repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("already approved");

    let approvals = app::models::ChangeRequestApproval::query()
        .filter(app::models::ChangeRequestApproval::change_request_id.eq(change_request.id))
        .count()
        .await?;

    assert_eq!(approvals, 1);

    Ok(())
}
