use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{
    Build, BuildStatus, ChangeRequest, ChangeRequestReviewRequest, JourneyEvent, Membership, Notification, Repository,
    Role, User,
};

mod common;

/// An explicit [review] policy of two human approvals, agent report not
/// counting.
const POLICY_TWO_HUMANS: &str = r#"
name = "CI"
on = ["push", "change_request"]

[review]
approvals = 2
agent = false

[jobs.test]
steps = [
    { run = "echo testing" },
]
"#;

/// Seeds a repository, opens change request #1, writes the given workflow
/// onto its head branch, and records a passing firing at the tip, as a push
/// would have fired it. Returns the repository, the author, the request, and
/// the tip sha.
async fn seed_policy_change_request(
    app: &Application,
    workflow: &str,
) -> laravel::Result<(Repository, User, ChangeRequest, String)> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Policy on the page")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[(".kiln/workflows/ci.toml", workflow)],
    )
    .await?;

    let tip = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    create!(Build {
        repository_id: repository.id,
        branch: change_request.head_branch.clone(),
        sha: tip.clone(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    Ok((repository, author, change_request, tip))
}

/// Creates another member of the repository with the given role.
async fn member(repository: &Repository, name: &str, email: &str, role: Role) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: email.to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role,
    })
    .await?;

    Ok(user)
}

/// Creates a write member of the repository, a valid reviewer.
async fn write_member(repository: &Repository, name: &str, email: &str) -> laravel::Result<User> {
    member(repository, name, email, Role::Write).await
}

/// Posts a review request with the given reviewer ids, as `actor`.
async fn request_review(
    app: &Application,
    actor: &User,
    change_request_id: u64,
    reviewer_ids: &[u64],
) -> laravel::testing::TestResponse {
    let fields = reviewer_ids
        .iter()
        .map(|id| ("reviewer_ids[]".to_owned(), id.to_string()))
        .collect::<Vec<_>>();

    app.post(format!("/change-requests/{change_request_id}/reviews"))
        .acting_as(actor)
        .form(fields)
        .await
}

/// The review request rows of one change request, oldest first.
async fn review_request_rows(change_request_id: u64) -> laravel::Result<Vec<ChangeRequestReviewRequest>> {
    ChangeRequestReviewRequest::query()
        .filter(ChangeRequestReviewRequest::change_request_id.eq(change_request_id))
        .order_by(ChangeRequestReviewRequest::id.asc())
        .get()
        .await
}

#[laravel::test]
async fn a_review_request_notifies_the_named_reviewers_only(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer_one = write_member(&repository, "Reviewer One", "one@example.com").await?;
    let reviewer_two = write_member(&repository, "Reviewer Two", "two@example.com").await?;
    // A write member who is NOT requested: they must hear nothing.
    let bystander = write_member(&repository, "Bystander", "bystander@example.com").await?;

    let mails = mail::fake();

    request_review(&app, &author, change_request.id, &[reviewer_one.id, reviewer_two.id])
        .await
        .assert_redirect();

    let tip = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    // Two rows, one per named reviewer, at the current tip.
    let rows = review_request_rows(change_request.id).await?;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.sha.as_deref() == Some(tip.as_str())));
    assert!(rows.iter().all(|row| row.requested_by_id == author.id));

    // The journey entry links to the change request.
    let event = JourneyEvent::first_where(
        JourneyEvent::kind.eq("change_request.review_requested")
            & JourneyEvent::change_request_id.eq(change_request.id),
    )
    .await?
    .unwrap();
    assert!(
        event
            .summary
            .contains(&format!("/change-requests/{}", change_request.id)),
        "summary links the change: {}",
        event.summary
    );

    // Notification rows exist for the named reviewers only.
    let notifications = Notification::query()
        .filter(Notification::journey_event_id.eq(event.id))
        .get()
        .await?;
    let mut notified = notifications.iter().map(|note| note.user_id).collect::<Vec<_>>();
    notified.sort_unstable();
    let mut expected = vec![reviewer_one.id, reviewer_two.id];
    expected.sort_unstable();
    assert_eq!(notified, expected, "only the named reviewers are notified");
    assert!(!notified.contains(&bystander.id));

    // Mails were queued to the named reviewers only, linked to the change.
    let queued = mails.queued::<app::mail::NotificationMail>();
    assert_eq!(
        queued.len(),
        2,
        "one queued mail per named reviewer, got {}",
        queued.len()
    );
    assert!(queued.iter().any(|message| message.has_to("one@example.com")));
    assert!(queued.iter().any(|message| message.has_to("two@example.com")));
    assert!(!queued.iter().any(|message| message.has_to("bystander@example.com")));
    assert!(
        queued.iter().all(|message| message
            .mailable()
            .url
            .as_deref()
            .is_some_and(|url| url.ends_with(&format!("/change-requests/{}", change_request.id)))),
        "the mail links the change request"
    );

    Ok(())
}

#[laravel::test]
async fn the_change_request_page_lists_each_reviewer_with_state(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer_one = write_member(&repository, "Reviewer One", "one@example.com").await?;

    request_review(&app, &author, change_request.id, &[reviewer_one.id])
        .await
        .assert_redirect();

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("Reviewer One")
        .assert_see(r#""state":"requested""#);

    Ok(())
}

#[laravel::test]
async fn the_author_and_read_only_members_cannot_be_named_as_reviewers(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reader = member(&repository, "Reader", "reader@example.com", Role::Read).await?;

    request_review(&app, &author, change_request.id, &[author.id])
        .await
        .assert_status(409)
        .assert_see("author cannot review");

    request_review(&app, &author, change_request.id, &[reader.id])
        .await
        .assert_status(409)
        .assert_see("not a write member");

    // Nothing was recorded for either refusal.
    assert_eq!(review_request_rows(change_request.id).await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn a_read_only_member_cannot_request_a_review(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reader = member(&repository, "Reader", "reader@example.com", Role::Read).await?;
    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    request_review(&app, &reader, change_request.id, &[reviewer.id])
        .await
        .assert_status(403);

    assert_eq!(review_request_rows(change_request.id).await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn an_empty_reviewer_list_is_refused(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    app.post(format!("/change-requests/{}/reviews", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("at least one reviewer");

    Ok(())
}

#[laravel::test]
async fn re_requesting_after_a_new_tip_refreshes_the_request(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    request_review(&app, &author, change_request.id, &[reviewer.id])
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

    // Re-requesting the same reviewer keeps one row, refreshed to the new tip.
    request_review(&app, &author, change_request.id, &[reviewer.id])
        .await
        .assert_redirect();

    let rows = review_request_rows(change_request.id).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].sha.as_deref(), Some(tip.as_str()));

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see(r#""state":"requested""#);

    Ok(())
}

#[laravel::test]
async fn a_new_tip_without_a_re_request_makes_the_request_stale(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    request_review(&app, &author, change_request.id, &[reviewer.id])
        .await
        .assert_redirect();

    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[("src/lib.rs", "pub fn changed() {}\n")],
    )
    .await?;

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("Reviewer")
        .assert_see(r#""state":"stale""#);

    Ok(())
}

#[laravel::test]
async fn a_review_request_can_be_withdrawn_by_the_requester_or_the_reviewer_only(
    app: Application,
) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;
    let other = write_member(&repository, "Other", "other@example.com").await?;

    request_review(&app, &author, change_request.id, &[reviewer.id])
        .await
        .assert_redirect();

    let row = review_request_rows(change_request.id).await?.pop().unwrap();

    // A write member who neither requested nor was named cannot withdraw it.
    app.delete(format!("/change-requests/{}/reviews/{}", change_request.id, row.id))
        .acting_as(&other)
        .await
        .assert_status(409);

    assert_eq!(review_request_rows(change_request.id).await?.len(), 1);

    // The requester withdraws it.
    app.delete(format!("/change-requests/{}/reviews/{}", change_request.id, row.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert_eq!(review_request_rows(change_request.id).await?.len(), 0);

    let withdrawn = JourneyEvent::first_where(
        JourneyEvent::kind.eq("change_request.review_withdrawn")
            & JourneyEvent::change_request_id.eq(change_request.id),
    )
    .await?
    .unwrap();
    assert!(
        withdrawn.summary.contains("withdrew the review request"),
        "{}",
        withdrawn.summary
    );

    Ok(())
}

#[laravel::test]
async fn an_approval_at_the_tip_shows_the_reviewer_as_approved(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    request_review(&app, &author, change_request.id, &[reviewer.id])
        .await
        .assert_redirect();

    // The reviewer approves at the current tip.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("Reviewer")
        .assert_see(r#""state":"approved""#);

    Ok(())
}

#[laravel::test]
async fn the_page_carries_the_declared_review_policy(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request, _tip) = seed_policy_change_request(&app, POLICY_TWO_HUMANS).await?;

    // The page's evidence area reads the explicit [review] table the branch
    // declares: approvals = 2, agent report not counting.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see(r#""review_policy":{"approvals":2,"agent":false}"#);

    Ok(())
}

#[laravel::test]
async fn the_page_lists_each_missing_landing_requirement_as_text(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_policy_change_request(&app, POLICY_TWO_HUMANS).await?;

    let reviewer_one = write_member(&repository, "Reviewer One", "one@example.com").await?;
    let reviewer_two = write_member(&repository, "Reviewer Two", "two@example.com").await?;

    // No approvals at the tip: the page names the exact count missing.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("approvals 0 of 2");

    // One approval at the tip: still one short, named as text.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer_one)
        .await
        .assert_redirect();

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("approvals 1 of 2");

    // A request for changes at the same tip is named with its note too.
    app.post(format!("/change-requests/{}/decisions", change_request.id))
        .acting_as(&reviewer_two)
        .form([("decision", "changes_requested"), ("note", "rename the variable")])
        .await
        .assert_redirect();

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("Reviewer Two requested changes at")
        .assert_see("rename the variable")
        .assert_see(r#""decision":"changes_requested""#)
        .assert_see(r#""note":"rename the variable""#);

    Ok(())
}

#[laravel::test]
async fn the_page_carries_the_review_forms_for_the_right_people(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    request_review(&app, &author, change_request.id, &[reviewer.id])
        .await
        .assert_redirect();

    // The author can request reviews (and not decide on their own change):
    // the page carries the request flag, the withdraw-able request row, and
    // the write members the review can be sent to.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see(r#""can_request_review":true"#)
        .assert_see(r#""can_decide":false"#)
        .assert_see(r#""write_members":[{"id":"#)
        .assert_see("Reviewer")
        .assert_see(r#""state":"requested""#);

    // The named reviewer is a write member who is not the author: they get
    // the decision form on this open change.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_see(r#""can_decide":true"#);

    Ok(())
}
