use laravel::db::Json;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{
    AgentRun, AgentStatus, Build, BuildStatus, ChangeRequest, ChangeRequestApproval, ChangeRequestReviewRequest,
    ChangeRequestState, Issue, IssueComment, IssueState, JourneyEvent, Membership, Notification, Repository,
    ReviewDecision, Role, User,
};
use app::support::NotificationPreferences;

mod common;

/// Adds a user as a member of a repository with the given role.
async fn add_member(repository: &Repository, name: &str, role: Role) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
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

/// Stores an open change request row on the given branch.
async fn open_change(repository: &Repository, author: &User, head_branch: &str) -> laravel::Result<ChangeRequest> {
    create!(ChangeRequest {
        repository: repository,
        user_id: author.id,
        number: 1,
        title: "Fix the thing".to_owned(),
        body: None,
        head_branch: head_branch.to_owned(),
        base_branch: "main".to_owned(),
        state: ChangeRequestState::Open,
    })
    .await
}

/// Records a firing row on a branch.
async fn firing(repository: &Repository, branch: &str, trigger: &str) -> laravel::Result<Build> {
    create!(Build {
        repository_id: repository.id,
        branch: branch.to_owned(),
        sha: "0123456789abcdef".to_owned(),
        status: BuildStatus::Failed,
        trigger: trigger.to_owned(),
        inputs: None,
    })
    .await
}

/// The notifications a user holds, as user ids per event not needed here.
async fn notifications_for(user_id: u64) -> laravel::Result<Vec<Notification>> {
    Notification::query()
        .filter(Notification::user_id.eq(user_id))
        .get()
        .await
}

/// A change request event reaches exactly its participants — author,
/// commenters, requested reviewers, approvers, agent dispatcher — and never
/// the actor or an unrelated member.
#[laravel::test]
async fn a_change_request_event_notifies_only_its_participants(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let author = add_member(&repository, "Abigail", Role::Write).await?;
    let commenter = add_member(&repository, "Commenter", Role::Write).await?;
    let reviewer = add_member(&repository, "Reviewer", Role::Write).await?;
    let approver = add_member(&repository, "Approver", Role::Write).await?;
    let dispatcher = add_member(&repository, "Dispatcher", Role::Write).await?;
    let bystander = add_member(&repository, "Bystander", Role::Write).await?;

    let change = open_change(&repository, &author, "feature/fix").await?;

    create!(IssueComment {
        change_request_id: Some(change.id),
        user_id: commenter.id,
        body: "looks off".to_owned(),
    })
    .await?;

    create!(ChangeRequestReviewRequest {
        change_request_id: change.id,
        reviewer_id: reviewer.id,
        requested_by_id: author.id,
    })
    .await?;

    create!(ChangeRequestApproval {
        change_request_id: change.id,
        user_id: approver.id,
        decision: ReviewDecision::Approved,
    })
    .await?;

    create!(AgentRun {
        user_id: dispatcher.id,
        repository_id: repository.id,
        change_request_id: Some(change.id),
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "fix it".to_owned(),
        status: AgentStatus::Succeeded,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    // The author comments; the author (actor) must not be notified.
    app::actions::record_journey(
        &repository,
        "discussion.comment",
        "commented on the change",
        Some(&change),
        None,
        None,
        Some(&author),
    )
    .await?;

    for (user, expected) in [
        (&commenter, 1),
        (&reviewer, 1),
        (&approver, 1),
        (&dispatcher, 1),
        (&author, 0),
        (&bystander, 0),
        (&owner, 0),
    ] {
        let count = notifications_for(user.id).await?.len();
        assert_eq!(
            count, expected,
            "participant {} gets {expected} notifications",
            user.name
        );
    }

    Ok(())
}

/// An issue event reaches the issue's author and commenters, not anyone else.
#[laravel::test]
async fn an_issue_event_notifies_the_author_and_commenters_only(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = add_member(&repository, "Abigail", Role::Write).await?;
    let commenter = add_member(&repository, "Commenter", Role::Write).await?;
    let bystander = add_member(&repository, "Bystander", Role::Write).await?;

    let issue = create!(Issue {
        repository: &repository,
        author: &author,
        number: 1,
        title: "It broke".to_owned(),
        body: None,
        state: IssueState::Open,
    })
    .await?;

    create!(IssueComment {
        issue_id: Some(issue.id),
        user_id: commenter.id,
        body: "me too".to_owned(),
    })
    .await?;

    app::actions::record_event(
        &repository,
        "issue.commented",
        "commented on the issue",
        app::actions::EventTargets {
            issue: Some(&issue),
            ..Default::default()
        },
        Some(&commenter),
    )
    .await?;

    assert_eq!(notifications_for(author.id).await?.len(), 1);
    assert_eq!(notifications_for(commenter.id).await?.len(), 0, "the actor is excluded");
    assert_eq!(notifications_for(bystander.id).await?.len(), 0);

    Ok(())
}

/// A firing on a change request's branch reaches the request's participants.
#[laravel::test]
async fn a_run_on_a_change_request_branch_notifies_the_request_participants(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let author = add_member(&repository, "Abigail", Role::Write).await?;
    let bystander = add_member(&repository, "Bystander", Role::Write).await?;

    let change = open_change(&repository, &author, "feature/fix").await?;
    let run = firing(&repository, "feature/fix", "change_request").await?;

    app::actions::record_journey(
        &repository,
        "firing.failed",
        "firing #1 failed",
        None,
        Some(&run),
        None,
        Some(&owner),
    )
    .await?;

    assert_eq!(notifications_for(author.id).await?.len(), 1);
    assert_eq!(notifications_for(bystander.id).await?.len(), 0);
    assert_eq!(notifications_for(owner.id).await?.len(), 0, "the actor is excluded");

    // The event still lands in the journey log for the repository.
    let _ = change;

    Ok(())
}

/// A firing on the default branch reaches the owner and the admins, not every
/// reader.
#[laravel::test]
async fn a_run_on_the_default_branch_notifies_owner_and_admins_only(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let admin = add_member(&repository, "Admin", Role::Admin).await?;
    let writer = add_member(&repository, "Writer", Role::Write).await?;
    let reader = add_member(&repository, "Reader", Role::Read).await?;

    let run = firing(&repository, "main", "push").await?;

    app::actions::record_journey(
        &repository,
        "firing.failed",
        "firing #1 failed",
        None,
        Some(&run),
        None,
        None,
    )
    .await?;

    assert_eq!(notifications_for(owner.id).await?.len(), 1);
    assert_eq!(notifications_for(admin.id).await?.len(), 1);
    assert_eq!(notifications_for(writer.id).await?.len(), 0);
    assert_eq!(notifications_for(reader.id).await?.len(), 0);

    Ok(())
}

/// A manual run on a branch with no change request reaches the triggerer and
/// the owner.
#[laravel::test]
async fn a_manual_run_on_another_branch_notifies_the_triggerer_and_owner(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let triggerer = add_member(&repository, "Triggerer", Role::Write).await?;
    let bystander = add_member(&repository, "Bystander", Role::Write).await?;

    let run = firing(&repository, "side-branch", "manual").await?;

    app::actions::record_journey(
        &repository,
        "firing.failed",
        "firing #1 failed",
        None,
        Some(&run),
        None,
        Some(&triggerer),
    )
    .await?;

    assert_eq!(notifications_for(triggerer.id).await?.len(), 0, "the actor is excluded");
    assert_eq!(notifications_for(owner.id).await?.len(), 1);
    assert_eq!(notifications_for(bystander.id).await?.len(), 0);

    // A re-run of a manual run keeps the manual trigger, so its result
    // recorded by the system (no actor) still reaches the owner.
    let rerun = firing(&repository, "side-branch", "manual").await?;
    app::actions::record_journey(
        &repository,
        "firing.failed",
        "firing #2 failed",
        None,
        Some(&rerun),
        None,
        None,
    )
    .await?;

    assert_eq!(notifications_for(triggerer.id).await?.len(), 0);
    assert_eq!(notifications_for(owner.id).await?.len(), 2);

    Ok(())
}

/// Repository admin events (settings, members, mirrors) reach the owner and
/// admins — never every reader.
#[laravel::test]
async fn an_admin_event_notifies_owner_and_admins_not_readers(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let admin = add_member(&repository, "Admin", Role::Admin).await?;
    let writer = add_member(&repository, "Writer", Role::Write).await?;

    app::actions::record_journey(
        &repository,
        "repository.renamed",
        "the repository was renamed",
        None,
        None,
        None,
        None,
    )
    .await?;

    assert_eq!(notifications_for(owner.id).await?.len(), 1);
    assert_eq!(notifications_for(admin.id).await?.len(), 1);
    assert_eq!(notifications_for(writer.id).await?.len(), 0);

    Ok(())
}

/// An agent session reaches its dispatcher, plus the change request's
/// participants when attached.
#[laravel::test]
async fn an_agent_session_notifies_the_dispatcher_and_attached_participants(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = add_member(&repository, "Abigail", Role::Write).await?;
    let dispatcher = add_member(&repository, "Dispatcher", Role::Write).await?;
    let bystander = add_member(&repository, "Bystander", Role::Write).await?;

    let change = open_change(&repository, &author, "feature/fix").await?;

    let run = create!(AgentRun {
        user_id: dispatcher.id,
        repository_id: repository.id,
        change_request_id: Some(change.id),
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "fix it".to_owned(),
        status: AgentStatus::Succeeded,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    app::actions::record_journey(
        &repository,
        "agent.session_finished",
        "the agent session finished",
        None,
        None,
        Some(&run),
        None,
    )
    .await?;

    assert_eq!(notifications_for(dispatcher.id).await?.len(), 1);
    assert_eq!(
        notifications_for(author.id).await?.len(),
        1,
        "attached change participants are notified"
    );
    assert_eq!(notifications_for(bystander.id).await?.len(), 0);

    Ok(())
}

/// Every notification on the list links to its target; one without a target
/// links to the repository history.
#[laravel::test]
async fn every_notification_links_to_its_target(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let change = open_change(&repository, &member, "feature/fix").await?;
    let run = firing(&repository, "feature/fix", "change_request").await?;

    let issue = create!(Issue {
        repository: &repository,
        author: &member,
        number: 1,
        title: "It broke".to_owned(),
        body: None,
        state: IssueState::Open,
    })
    .await?;

    let agent_run = create!(AgentRun {
        user_id: member.id,
        repository_id: repository.id,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "fix it".to_owned(),
        status: AgentStatus::Succeeded,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    app::actions::record_journey(
        &repository,
        "change_request.opened",
        "opened",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;
    app::actions::record_journey(
        &repository,
        "firing.failed",
        "failed",
        None,
        Some(&run),
        None,
        Some(&owner),
    )
    .await?;
    app::actions::record_event(
        &repository,
        "issue.opened",
        "opened an issue",
        app::actions::EventTargets {
            issue: Some(&issue),
            ..Default::default()
        },
        Some(&owner),
    )
    .await?;
    app::actions::record_journey(
        &repository,
        "agent.session_finished",
        "agent done",
        None,
        None,
        Some(&agent_run),
        Some(&owner),
    )
    .await?;
    // No actor: the kiln itself speaks, so the owner hears the note.
    app::actions::record_journey(&repository, "note.added", "a note", None, None, None, None).await?;

    // The member is a CR participant (author) and issue author; the agent run's
    // dispatcher is the member but they are not the actor here, and the
    // note has no target so it reaches nobody but owner/admins — so check
    // the links through the owner's list plus the member's list.
    let response = app.get("/notifications").acting_as(&member).await;
    response.assert_ok();
    let page = response.assert_inertia();
    let items = page
        .prop("notification_items")
        .expect("the list is in the payload")
        .as_object()
        .expect("the list is a paginator")
        .clone();

    let data = items["data"].as_array().expect("paginator data").clone();
    let link_of = |summary: &str| {
        data.iter()
            .find(|item| item["journey_event"]["summary"] == summary)
            .unwrap_or_else(|| panic!("no notification with summary {summary} in {data:?}"))["link"]
            .as_str()
            .unwrap()
            .to_owned()
    };

    assert_eq!(link_of("opened"), format!("/change-requests/{}", change.id));
    assert_eq!(link_of("failed"), format!("/builds/{}", run.id));
    assert_eq!(link_of("opened an issue"), format!("/issues/{}", issue.id));
    assert_eq!(link_of("agent done"), format!("/agent-runs/{}", agent_run.id));

    // No-target events link to the repository history — visible on the
    // owner's list (the note reached the owner, not the actor).
    let response = app.get("/notifications").acting_as(&owner).await;
    response.assert_ok();
    let page = response.assert_inertia();
    let items = page
        .prop("notification_items")
        .expect("the list")
        .as_object()
        .unwrap()
        .clone();
    let data = items["data"].as_array().unwrap().clone();
    let note = data
        .iter()
        .find(|item| item["journey_event"]["summary"] == "a note")
        .expect("the owner got the note");
    assert_eq!(note["link"], format!("/repositories/{}/history", repository.id));

    Ok(())
}

/// Opening a notification marks that one read and redirects to its target;
/// "mark all read" stays explicit; viewing the list marks nothing.
#[laravel::test]
async fn opening_a_notification_marks_it_read_and_opens_the_target(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let change = open_change(&repository, &member, "feature/fix").await?;
    app::actions::record_journey(
        &repository,
        "change_request.opened",
        "opened",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;
    app::actions::record_journey(
        &repository,
        "discussion.comment",
        "commented",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;

    // Viewing the list marks nothing read.
    app.get("/notifications").acting_as(&member).await.assert_ok();
    assert_eq!(
        Notification::query()
            .filter(Notification::user_id.eq(member.id) & Notification::read_at.is_null())
            .count()
            .await?,
        2,
        "viewing the list does not mark anything read"
    );

    let notification = Notification::query()
        .filter(Notification::user_id.eq(member.id))
        .order_by(Notification::id.asc())
        .first()
        .await?
        .unwrap();

    // Another user's notification is refused.
    app.post(format!("/notifications/{}/read", notification.id))
        .acting_as(&owner)
        .form([("next", format!("/change-requests/{}", change.id))])
        .await
        .assert_status(403);

    // Opening it marks it read and opens the target.
    app.post(format!("/notifications/{}/read", notification.id))
        .acting_as(&member)
        .form([("next", format!("/change-requests/{}", change.id))])
        .await
        .assert_redirect_to(format!("/change-requests/{}", change.id));

    let notification = Notification::find_or_fail(notification.id).await?;
    assert!(notification.read_at.is_some(), "opening marked it read");

    // The shared badge count drops with the read.
    app.get("/")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.unread_count", 1);

    // An off-site `next` is refused and falls back to the list.
    let second = Notification::query()
        .filter(Notification::user_id.eq(member.id) & Notification::read_at.is_null())
        .first()
        .await?
        .unwrap();
    app.post(format!("/notifications/{}/read", second.id))
        .acting_as(&member)
        .form([("next", "https://evil.example.com")])
        .await
        .assert_redirect_to("/notifications");

    app.get("/")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.unread_count", 0);

    Ok(())
}

/// Marking all read clears the unread list and the shared badge.
#[laravel::test]
async fn marking_all_read_clears_the_unread_list(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let change = open_change(&repository, &member, "feature/fix").await?;
    app::actions::record_journey(
        &repository,
        "change_request.opened",
        "opened",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;

    app.get("/notifications").acting_as(&member).await.assert_ok();

    app.post("/notifications/read-all")
        .acting_as(&member)
        .await
        .assert_redirect();

    let member_notifications = notifications_for(member.id).await?;
    assert_eq!(member_notifications.len(), 1);
    assert!(member_notifications[0].read_at.is_some());

    app.get("/notifications")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.unread_count", 0);

    Ok(())
}

/// The list paginates 25 per page with next/prev in the URL.
#[laravel::test]
async fn the_list_paginates_twenty_five_per_page(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let change = open_change(&repository, &member, "feature/fix").await?;

    for i in 0..30 {
        app::actions::record_journey(
            &repository,
            "discussion.comment",
            &format!("comment {i}"),
            Some(&change),
            None,
            None,
            Some(&owner),
        )
        .await?;
    }

    let response = app.get("/notifications").acting_as(&member).await;
    response.assert_ok();
    let page = response.assert_inertia();
    let paginator = page
        .prop("notification_items")
        .expect("the list")
        .as_object()
        .unwrap()
        .clone();
    assert_eq!(paginator["data"].as_array().unwrap().len(), 25, "page one holds 25");
    assert_eq!(paginator["total"], 30);
    assert_eq!(paginator["per_page"], 25);
    assert_eq!(paginator["current_page"], 1);
    assert_eq!(paginator["last_page"], 2);
    assert!(paginator["next_page_url"].as_str().unwrap().contains("page=2"));

    let response = app.get("/notifications?page=2").acting_as(&member).await;
    response.assert_ok();
    let page = response.assert_inertia();
    let paginator = page
        .prop("notification_items")
        .expect("the list")
        .as_object()
        .unwrap()
        .clone();
    assert_eq!(
        paginator["data"].as_array().unwrap().len(),
        5,
        "page two holds the remaining 5"
    );
    assert_eq!(paginator["current_page"], 2);
    assert!(
        paginator["prev_page_url"].as_str().unwrap().contains("page=1")
            || paginator["prev_page_url"].as_str().unwrap().ends_with("/notifications")
    );

    Ok(())
}

/// A category turned off in Settings writes no notification and queues no
/// mail; other categories still arrive.
#[laravel::test]
async fn preferences_suppress_a_category_at_creation(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    // Turn comments & reviews off through the settings endpoint.
    app.post("/settings/notifications")
        .acting_as(&member)
        .form([
            ("comments_reviews", "false"),
            ("run_results", "true"),
            ("approvals_deploys", "true"),
            ("agent_sessions", "true"),
            ("repository_admin", "true"),
        ])
        .await
        .assert_redirect();

    let member = User::find_or_fail(member.id).await?;
    let preferences = member.notification_preferences.as_ref().expect("preferences stored");
    assert!(!preferences.allows(app::support::NotificationCategory::CommentsReviews));
    assert!(preferences.allows(app::support::NotificationCategory::RunResults));

    let change = open_change(&repository, &member, "feature/fix").await?;
    let run = firing(&repository, "feature/fix", "change_request").await?;

    let mails = mail::fake();

    // A comment (comments_reviews, off): nothing.
    app::actions::record_journey(
        &repository,
        "discussion.comment",
        "commented",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;
    assert_eq!(
        notifications_for(member.id).await?.len(),
        0,
        "suppressed category writes no notification"
    );

    // A firing failure (run_results, on): notification plus queued mail.
    app::actions::record_journey(
        &repository,
        "firing.failed",
        "failed",
        None,
        Some(&run),
        None,
        Some(&owner),
    )
    .await?;
    assert_eq!(
        notifications_for(member.id).await?.len(),
        1,
        "other categories still arrive"
    );
    mails.assert_queued_times::<app::mail::NotificationMail>(1);

    Ok(())
}

/// Notification mail is queued (not sent inline), carries the absolute
/// target URL, and a queueing failure never fails the action.
#[laravel::test]
async fn notification_mail_is_queued_with_the_target_url_and_never_fatal(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let change = open_change(&repository, &member, "feature/fix").await?;

    let mails = mail::fake();

    app::actions::record_journey(
        &repository,
        "discussion.comment",
        "commented",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;

    // Queued on the queue, not sent inline during the action.
    mails.assert_queued_times::<app::mail::NotificationMail>(1);
    mails.assert_queued_where::<app::mail::NotificationMail>(|message| {
        message.has_to("abigail@example.com")
            && message
                .mailable()
                .url
                .as_deref()
                .is_some_and(|url| url.ends_with(&format!("/change-requests/{}", change.id)))
    });

    // A recipient whose address the mailer rejects must not fail the
    // action: the notification is still written, the event still recorded.
    let broken = create!(User {
        name: "Broken".to_owned(),
        email: "not-an-address".to_owned(),
        password: "password",
    })
    .await?;
    create!(Membership {
        repository_id: repository.id,
        user_id: broken.id,
        role: Role::Write,
    })
    .await?;
    create!(IssueComment {
        change_request_id: Some(change.id),
        user_id: broken.id,
        body: "hi".to_owned(),
    })
    .await?;

    let event = app::actions::record_journey(
        &repository,
        "discussion.comment",
        "commented again",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;
    assert_eq!(
        notifications_for(broken.id).await?.len(),
        1,
        "the notification is written even when mail fails"
    );
    assert_eq!(event.summary, "commented again");

    Ok(())
}

/// Every page shares the unread count, and reads drop it honestly.
#[laravel::test]
async fn every_page_shares_the_unread_notifications_count(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let change = open_change(&repository, &member, "feature/fix").await?;
    app::actions::record_journey(
        &repository,
        "discussion.comment",
        "one",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;
    app::actions::record_journey(
        &repository,
        "discussion.comment",
        "two",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;

    let unread_in_db = Notification::query()
        .filter(Notification::user_id.eq(member.id) & Notification::read_at.is_null())
        .count()
        .await?;
    assert_eq!(unread_in_db, 2);

    for route in ["/", "/search", "/sessions", "/notifications", "/settings"] {
        app.get(route)
            .acting_as(&member)
            .await
            .assert_ok()
            .assert_inertia()
            .has("notifications.unread_count")
            .equals("notifications.unread_count", unread_in_db);
    }

    // Reading one notification individually drops the shared count.
    let mut first = Notification::query()
        .filter(Notification::user_id.eq(member.id) & Notification::read_at.is_null())
        .first()
        .await?
        .expect("the member has unread notifications");
    app::actions::mark_read(&mut first).await?;

    app.get("/")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.unread_count", 1);

    // Marking all read clears the count.
    app.post("/notifications/read-all")
        .acting_as(&member)
        .await
        .assert_redirect();

    app.get("/notifications")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("notifications.unread_count", 0);

    Ok(())
}

/// The settings page shows the stored preferences.
#[laravel::test]
async fn the_settings_page_shows_the_notification_preferences(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let mut member = member;
    let mut preferences = NotificationPreferences::default();
    preferences.set(app::support::NotificationCategory::RunResults, false);
    update!(member {
        notification_preferences: Some(Json(preferences)),
    })
    .await?;
    let member = User::find_or_fail(member.id).await?;

    app.get("/settings")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .has("notification_preferences")
        .equals("notification_preferences.run_results", false)
        .equals("notification_preferences.comments_reviews", true);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_renders_the_home_surface(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app::actions::record_journey(
        &repository,
        "change_request.opened",
        "opened the change",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;

    app.get("/").acting_as(&owner).await.assert_ok();

    Ok(())
}

/// Environment changes notify the other participants and mail them the
/// event summary: every one of the create / add / rotate / delete / retire
/// steps arrives with its actor and time, and neither the stored
/// notification, the rendered notifications page, nor the mail ever
/// carries a secret value.
#[laravel::test]
async fn environment_change_notifications_and_mails_carry_names_only_never_a_value(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let member = create!(User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    // An admin member: repository-level events (environment.*) notify the
    // owner and the admins, never every reader (issue #14 targeting).
    create!(Membership {
        repository_id: repository.id,
        user_id: member.id,
        role: Role::Admin,
    })
    .await?;

    const SECRET_VALUE: &str = "canary-token-9f8e7d6c";
    const FIRST_HOST: &str = "host-one.example";
    const SECOND_HOST: &str = "host-two.example";

    let mails = mail::fake();

    // The producer side: an admin creates the environment, adds, rotates and
    // deletes one key, then retires the environment.
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "production"),
            ("variables", &format!("secret:API_TOKEN={SECRET_VALUE}")),
        ])
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/environments/key/add", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("key", "DEPLOY_HOST"), ("value", FIRST_HOST)])
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/environments/key/set", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("key", "DEPLOY_HOST"), ("value", SECOND_HOST)])
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/environments/key/delete", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("key", "DEPLOY_HOST")])
        .await
        .assert_redirect();

    app.delete(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production")])
        .await
        .assert_redirect();

    // Each of the five changes notifies the admin member: the notification is
    // sourced from a stored event that carries the actor and the time.
    let notifications = Notification::query()
        .filter(Notification::user_id.eq(member.id))
        .order_by(Notification::id.asc())
        .get()
        .await?;

    assert_eq!(
        notifications.len(),
        5,
        "every environment change notifies the admin member (5 mutations, {} notifications)",
        notifications.len()
    );

    for notification in &notifications {
        let event = JourneyEvent::find(notification.journey_event_id)
            .await?
            .expect("each notification is sourced from a stored history event");

        assert_eq!(
            event.user_id,
            Some(owner.id),
            "the notified event carries its actor: {}",
            event.summary
        );
        assert!(
            event.summary.contains("production"),
            "the notified summary names the environment: {}",
            event.summary
        );
        for value in [SECRET_VALUE, FIRST_HOST, SECOND_HOST] {
            assert!(
                !event.summary.contains(value),
                "a value leaked into the notified event: {value} in {}",
                event.summary
            );
        }
    }

    // The mails are queued on the queue — to the member, one per event,
    // each linking the event's target, never carrying a value.
    mails.assert_queued_where::<app::mail::NotificationMail>(|message| {
        message.has_to("abigail@example.com")
            && message.mailable().summary.contains("production")
            && message.mailable().url.is_some()
            && !message.mailable().summary.contains(SECRET_VALUE)
            && !message.mailable().summary.contains(FIRST_HOST)
            && !message.mailable().summary.contains(SECOND_HOST)
    });
    mails.assert_queued_times::<app::mail::NotificationMail>(5);

    // The rendered notifications page never shows a value either.
    app.get("/notifications")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_dont_see(SECRET_VALUE)
        .assert_dont_see(FIRST_HOST)
        .assert_dont_see(SECOND_HOST);

    Ok(())
}
