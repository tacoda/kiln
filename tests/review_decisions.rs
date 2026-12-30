use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{
    Build, BuildStatus, ChangeRequest, ChangeRequestApproval, JourneyEvent, Membership, Repository, ReviewDecision,
    Role, User,
};

mod common;

/// Plain CI: no [review] table and no kiln/agent step, so no review policy is
/// declared and only an unresolved request for changes can block landing.
const PLAIN_CI: &str = r#"
name = "CI"
on = ["push", "change_request"]

[jobs.test]
steps = [
    { run = "echo testing" },
]
"#;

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

/// Seeds a repository, opens change request #1 (`change/1`), writes the given
/// workflow onto its head branch, and records a passing firing at the tip.
/// Returns the repository, the author, the request, and the tip sha.
async fn seed_change_request(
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
        .form([("title", "Decisions at the tip")])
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

    record_passing_firing(&repository, &change_request.head_branch, &tip).await?;

    Ok((repository, author, change_request, tip))
}

/// Records a passing firing at the given sha, as a push would have fired it.
async fn record_passing_firing(repository: &Repository, branch: &str, sha: &str) -> laravel::Result<Build> {
    create!(Build {
        repository,
        branch: branch.to_owned(),
        sha: sha.to_owned(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await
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

/// Posts a decision on the change request as `actor`. A `None` note leaves
/// the field out of the form entirely.
async fn post_decision(
    app: &Application,
    actor: &User,
    change_request_id: u64,
    note: Option<&str>,
) -> laravel::testing::TestResponse {
    let mut fields = vec![("decision".to_owned(), "changes_requested".to_owned())];

    if let Some(note) = note {
        fields.push(("note".to_owned(), note.to_owned()));
    }

    app.post(format!("/change-requests/{change_request_id}/decisions"))
        .acting_as(actor)
        .form(fields)
        .await
}

/// The decision rows of one change request, oldest first.
async fn decision_rows(change_request_id: u64) -> laravel::Result<Vec<ChangeRequestApproval>> {
    ChangeRequestApproval::query()
        .filter(ChangeRequestApproval::change_request_id.eq(change_request_id))
        .order_by(ChangeRequestApproval::id.asc())
        .get()
        .await
}

#[laravel::test]
async fn a_request_for_changes_is_recorded_at_the_tip_with_its_note_and_shown(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, tip) = seed_change_request(&app, PLAIN_CI).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    app.post(format!("/change-requests/{}/decisions", change_request.id))
        .acting_as(&reviewer)
        .form([
            ("decision", "changes_requested"),
            ("note", "please rename the variable"),
        ])
        .await
        .assert_redirect();

    // The decision is recorded with the tip sha, the decision, and the note.
    let rows = decision_rows(change_request.id).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].user_id, reviewer.id);
    assert_eq!(rows[0].sha.as_deref(), Some(tip.as_str()));
    assert_eq!(rows[0].decision, ReviewDecision::ChangesRequested);
    assert_eq!(rows[0].note.as_deref(), Some("please rename the variable"));

    // The journey log carries it with the note.
    let event = JourneyEvent::first_where(
        JourneyEvent::kind.eq("change_request.changes_requested")
            & JourneyEvent::change_request_id.eq(change_request.id),
    )
    .await?
    .unwrap();
    assert!(
        event.summary.contains("requested changes on change request #1 at"),
        "{}",
        event.summary
    );
    assert!(
        event.summary.contains("please rename the variable"),
        "{}",
        event.summary
    );

    // The case file shows the note and the decision.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("please rename the variable")
        .assert_see("changes_requested");

    Ok(())
}

#[laravel::test]
async fn a_request_for_changes_without_a_note_is_refused(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request, _tip) = seed_change_request(&app, PLAIN_CI).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    let page = format!("/change-requests/{}", change_request.id);

    // No note field at all: the input validation refuses it, back to the page.
    app.post(format!("/change-requests/{}/decisions", change_request.id))
        .acting_as(&reviewer)
        .from(&page)
        .form([("decision", "changes_requested")])
        .await
        .assert_redirect_back_with_errors(&["note"]);

    // A blank note: also refused, nothing is recorded.
    app.post(format!("/change-requests/{}/decisions", change_request.id))
        .acting_as(&reviewer)
        .from(&page)
        .form([("decision", "changes_requested"), ("note", "   ")])
        .await
        .assert_redirect_back_with_errors(&["note"]);

    assert_eq!(decision_rows(change_request.id).await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn re_deciding_at_the_same_tip_replaces_the_decision(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request, tip) = seed_change_request(&app, PLAIN_CI).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    post_decision(&app, &reviewer, change_request.id, Some("first note"))
        .await
        .assert_redirect();

    post_decision(&app, &reviewer, change_request.id, Some("second note"))
        .await
        .assert_redirect();

    // One row per reviewer per tip: the second decision replaced the first.
    let rows = decision_rows(change_request.id).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].sha.as_deref(), Some(tip.as_str()));
    assert_eq!(rows[0].note.as_deref(), Some("second note"));

    Ok(())
}

#[laravel::test]
async fn a_request_for_changes_blocks_landing_at_that_tip_and_shows_on_the_page(
    app: Application,
) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_change_request(&app, PLAIN_CI).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    post_decision(&app, &reviewer, change_request.id, Some("rename the variable"))
        .await
        .assert_redirect();

    // The landing at that tip is refused, naming the request for changes.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("requested changes");

    // The same blocker is shared with the case file as text.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_see("Reviewer requested changes at")
        .assert_see("rename the variable");

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Open);

    Ok(())
}

#[laravel::test]
async fn a_new_tip_stales_the_request_for_changes(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip1) = seed_change_request(&app, PLAIN_CI).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    post_decision(&app, &reviewer, change_request.id, Some("rename the variable"))
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("requested changes");

    // A new commit moves the branch tip, and a firing at the new tip passes.
    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[("src/lib.rs", "pub fn changed() {}\n")],
    )
    .await?;

    let tip2 = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    record_passing_firing(&repository, &change_request.head_branch, &tip2).await?;

    // The request for changes named the old commit, so it no longer blocks.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Merged);

    // The stale decision stays on the record.
    let rows = decision_rows(change_request.id).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].decision, ReviewDecision::ChangesRequested);

    Ok(())
}

#[laravel::test]
async fn a_reviewer_resolves_changes_by_approving_at_the_same_tip(app: Application) -> laravel::Result<()> {
    // The legacy kiln/agent workflow: one human approval satisfies the review.
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let tip = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    post_decision(&app, &reviewer, change_request.id, Some("rename the variable"))
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("requested changes");

    // The reviewer approves the same commit: the approval replaces the
    // request for changes at that tip.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    let rows = decision_rows(change_request.id).await?;
    let at_tip: Vec<_> = rows
        .iter()
        .filter(|row| row.user_id == reviewer.id && row.sha.as_deref() == Some(tip.as_str()))
        .collect();
    assert_eq!(at_tip.len(), 1, "one decision per reviewer per tip");
    assert_eq!(at_tip[0].decision, ReviewDecision::Approved);

    // The landing now succeeds on that one approval.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Merged);

    Ok(())
}

#[laravel::test]
async fn the_author_cannot_request_changes_and_read_members_cannot_decide(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_change_request(&app, PLAIN_CI).await?;

    let reader = member(&repository, "Reader", "reader@example.com", Role::Read).await?;

    // The author cannot decide on their own change.
    post_decision(&app, &author, change_request.id, Some("a note"))
        .await
        .assert_status(409)
        .assert_see("author cannot request changes");

    // A read-only member cannot decide either — on decisions or approvals.
    post_decision(&app, &reader, change_request.id, Some("a note"))
        .await
        .assert_status(403);

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reader)
        .await
        .assert_status(403);

    assert_eq!(decision_rows(change_request.id).await?.len(), 0);

    Ok(())
}

#[laravel::test]
async fn an_explicit_policy_names_both_the_missing_approvals_and_the_changes_request(
    app: Application,
) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_change_request(&app, POLICY_TWO_HUMANS).await?;

    let reviewer_one = write_member(&repository, "Reviewer One", "one@example.com").await?;
    let reviewer_two = write_member(&repository, "Reviewer Two", "two@example.com").await?;

    // One approval at the tip: not enough for approvals = 2.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer_one)
        .await
        .assert_redirect();

    // Another reviewer requests changes at the same tip.
    post_decision(&app, &reviewer_two, change_request.id, Some("rename the variable"))
        .await
        .assert_redirect();

    // The landing refusal names both blockers.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("approvals 1 of 2")
        .assert_see("requested changes");

    Ok(())
}

#[laravel::test]
async fn a_reviewer_can_approve_again_at_a_new_tip(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request, tip1) = seed_change_request(&app, PLAIN_CI).await?;

    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    // Approving twice at the same tip is still refused.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_status(409)
        .assert_see("you already approved");

    // A new commit moves the tip; a firing at the new tip passes.
    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[("src/lib.rs", "pub fn changed() {}\n")],
    )
    .await?;

    let tip2 = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    assert_ne!(tip1, tip2);

    record_passing_firing(&repository, &change_request.head_branch, &tip2).await?;

    // Approving at the new tip is a new decision, not a refusal.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    // Both decisions stay on the record, one per tip.
    let rows = decision_rows(change_request.id).await?;
    assert_eq!(rows.len(), 2, "history keeps one row per tip");
    let mut shas: Vec<_> = rows.iter().map(|row| row.sha.clone()).collect();
    shas.sort();
    let mut expected = vec![Some(tip1), Some(tip2)];
    expected.sort();
    assert_eq!(shas, expected);
    assert!(rows.iter().all(|row| row.decision == ReviewDecision::Approved));

    Ok(())
}
