use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, ChangeRequest, JourneyEvent, Membership, Role, User};

mod common;

/// The page's embedded JSON escapes forward slashes; match hrefs the way
/// they appear in the response body.
fn json_href(path: &str) -> String {
    path.replace('/', r"\/")
}

/// The history page is the repository's event log: URL-backed, newest first,
/// labeled, and linkable to the work each event concerns.
#[laravel::test]
async fn the_history_page_renders_events_with_labels_actors_and_target_links(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Add the history tab")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&owner)
        .form([("title", "Document the history tab")])
        .await
        .assert_redirect();

    let issue = app::models::Issue::first_where(app::models::Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "0123456789abcdef".to_owned(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
    })
    .await?;

    app::actions::record_journey(
        &repository,
        "change_request.opened",
        "Taylor opened change request #1",
        Some(&change_request),
        None,
        None,
        Some(&owner),
    )
    .await?;

    app::actions::record_journey(
        &repository,
        "firing.started",
        "run #1 started on main",
        None,
        Some(&build),
        None,
        None,
    )
    .await?;

    app::actions::record_event(
        &repository,
        "issue.commented",
        "Taylor commented on issue #1",
        app::actions::EventTargets {
            issue: Some(&issue),
            ..Default::default()
        },
        Some(&owner),
    )
    .await?;

    app.get(format!("/repositories/{}/history", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        // each row carries its kind (rendered through the shared label map
        // in the UI), summary, and actor
        .assert_see("change_request.opened")
        .assert_see("firing.started")
        .assert_see("issue.commented")
        .assert_see("Taylor opened change request #1")
        .assert_see("run #1 started on main")
        // a missing actor reads as "system"
        .assert_see(r#""actor":null"#)
        .assert_see("system")
        .assert_see("Taylor")
        // links to the change request, the run, and the issue
        .assert_see(&json_href(&format!("/change-requests/{}", change_request.id)))
        .assert_see(&json_href(&format!("/builds/{}", build.id)))
        .assert_see(&json_href(&format!("/issues/{}", issue.id)));

    Ok(())
}

/// The history is paginated 50 per page, newest first, and the page links
/// carry the active filter along.
#[laravel::test]
async fn the_history_paginates_newest_first_50_per_page(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    for i in 0..55 {
        app::actions::record_journey(
            &repository,
            "member.added",
            &format!("event-{i:03}"),
            None,
            None,
            None,
            Some(&owner),
        )
        .await?;
    }

    app::actions::record_journey(&repository, "firing.started", "the only run", None, None, None, None).await?;

    // 56 events total: page 1 is the 50 newest (the run plus event-054 down
    // to event-006), and the page links carry the query string along.
    app.get(format!("/repositories/{}/history", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("event-054")
        .assert_see("event-006")
        .assert_see("the only run")
        .assert_dont_see("event-005")
        .assert_see("page=2");

    app.get(format!("/repositories/{}/history?page=2", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("event-005")
        .assert_see("event-000")
        .assert_dont_see("event-006")
        .assert_dont_see("the only run");

    // The filter survives pagination: page 2 of the admin group has the last
    // five member events and not the run.
    app.get(format!("/repositories/{}/history?kind=admin&page=2", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("event-004")
        .assert_see("event-000")
        .assert_dont_see("the only run");

    Ok(())
}

/// Kind-group and actor filters ride in the URL, with a clear filter and an
/// empty state.
#[laravel::test]
async fn the_history_filters_by_kind_group_and_actor_via_the_url(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app::actions::record_journey(
        &repository,
        "member.added",
        "an admin action",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;
    app::actions::record_journey(&repository, "firing.started", "a run action", None, None, None, None).await?;

    let url = format!("/repositories/{}/history", repository.id);

    app.get(format!("{url}?kind=admin"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("an admin action")
        .assert_dont_see("a run action")
        // the filter state rides in the page props, so the URL is the state
        .assert_see(r#""kind":"admin""#);

    app.get(format!("{url}?kind=runs"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("a run action")
        .assert_dont_see("an admin action");

    app.get(format!("{url}?actor=system"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("a run action")
        .assert_dont_see("an admin action")
        .assert_see(r#""actor":"system""#);

    app.get(format!("{url}?actor={}", owner.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("an admin action")
        .assert_dont_see("a run action");

    // A filter that matches nothing: an empty page of events.
    app.get(format!("{url}?kind=deploys"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""data":[]"#)
        .assert_see(r#""total":0"#);

    // No events at all: an empty page of events.
    let (empty_repo, _sha) = common::seed_repository("Otwell", "empty-repo").await?;
    let empty_owner = empty_repo.user().first_or_fail().await?;

    app.get(format!("/repositories/{}/history", empty_repo.id))
        .acting_as(&empty_owner)
        .await
        .assert_ok()
        .assert_see(r#""data":[]"#)
        .assert_see(r#""total":0"#);

    Ok(())
}

/// Permissions match the repository page: guests are sent to login, and only
/// owners and members can read the history. One repository's events never
/// leak into another's.
#[laravel::test]
async fn the_history_matches_repository_view_permissions(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.get(format!("/repositories/{}/history", repository.id))
        .await
        .assert_redirect();

    let stranger = create!(User {
        name: "Stranger".to_owned(),
        email: "stranger@example.com".to_owned(),
        password: "password",
    })
    .await?;

    app.get(format!("/repositories/{}/history", repository.id))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    create!(Membership {
        repository_id: repository.id,
        user_id: stranger.id,
        role: Role::Read,
    })
    .await?;

    app::actions::record_journey(
        &repository,
        "member.added",
        "taylor's own event",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;

    let (other, _sha) = common::seed_repository("Otwell", "other-repo").await?;
    let other_owner = other.user().first_or_fail().await?;
    app::actions::record_journey(
        &other,
        "member.added",
        "someone else's event",
        None,
        None,
        None,
        Some(&other_owner),
    )
    .await?;

    // A read member sees the history, but only this repository's events.
    app.get(format!("/repositories/{}/history", repository.id))
        .acting_as(&stranger)
        .await
        .assert_ok()
        .assert_see("taylor's own event")
        .assert_dont_see("someone else's event");

    Ok(())
}

/// Creating a repository writes its lifecycle event.
#[laravel::test]
async fn creating_a_repository_records_history(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor".to_owned(),
        email: "taylor@example.com".to_owned(),
        password: "password",
    })
    .await?;

    app.post("/repositories")
        .acting_as(&user)
        .form([("name", "kiln-demo"), ("commands", "echo hi")])
        .await
        .assert_redirect();

    let repository = app::models::Repository::first_where(app::models::Repository::name.eq("kiln-demo"))
        .await?
        .unwrap();

    let event = JourneyEvent::first_where(
        JourneyEvent::repository_id.eq(repository.id) & JourneyEvent::kind.eq("repository.created"),
    )
    .await?
    .expect("a repository.created event");

    assert_eq!(event.user_id, Some(user.id));
    assert!(event.summary.contains("created the repository"));

    Ok(())
}

/// Member add, role change, and remove each write their own event.
#[laravel::test]
async fn member_actions_record_history(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let teammate = create!(User {
        name: "Teammate".to_owned(),
        email: "teammate@example.com".to_owned(),
        password: "password",
    })
    .await?;

    app.post(format!("/repositories/{}/members", repository.id))
        .acting_as(&owner)
        .form([("email", "teammate@example.com"), ("role", "write")])
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/members", repository.id))
        .acting_as(&owner)
        .form([("email", "teammate@example.com"), ("role", "admin")])
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/members/delete", repository.id))
        .acting_as(&owner)
        .form([("user_id", teammate.id.to_string())])
        .await
        .assert_redirect();

    let kinds: Vec<String> = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .order_by(JourneyEvent::id.asc())
        .pluck(JourneyEvent::kind)
        .await?;

    assert_eq!(kinds, vec!["member.added", "member.role_changed", "member.removed"]);

    let role_change = JourneyEvent::first_where(
        JourneyEvent::repository_id.eq(repository.id) & JourneyEvent::kind.eq("member.role_changed"),
    )
    .await?
    .unwrap();

    assert!(role_change.summary.contains("write"));
    assert!(role_change.summary.contains("admin"));

    Ok(())
}

/// Environment (secret) changes record their own history events — the
/// creation, the per-key change on an existing environment, the retire —
/// with names and counts only, never a value.
#[laravel::test]
async fn environment_changes_record_history_without_secret_values(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "production"),
            ("variables", "secret:API_KEY=hunter2\nPLAIN=visible"),
        ])
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "secret:API_KEY=hunter2")])
        .await
        .assert_redirect();

    app.delete(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production")])
        .await
        .assert_redirect();

    let events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .order_by(JourneyEvent::id.asc())
        .get()
        .await?;

    let kinds: Vec<&str> = events.iter().map(|event| event.kind.as_str()).collect();

    assert_eq!(
        kinds,
        vec!["environment.added", "environment.key.rotated", "environment.retired"]
    );

    for event in &events {
        assert_eq!(
            event.user_id,
            Some(owner.id),
            "every environment event carries its actor: {}",
            event.summary
        );
        assert!(
            event.summary.contains("production"),
            "summary names the environment: {}",
            event.summary
        );
        assert!(
            !event.summary.contains("hunter2"),
            "secret value leaked: {}",
            event.summary
        );
        assert!(
            !event.summary.contains("visible"),
            "variable value leaked: {}",
            event.summary
        );
    }

    assert!(
        events[0].summary.contains("2 variables"),
        "the creation names the posted variable count: {}",
        events[0].summary
    );
    assert!(
        events[1].summary.contains("API_KEY"),
        "the per-key change names the key: {}",
        events[1].summary
    );

    // The page itself never shows a secret value either.
    app.get(format!("/repositories/{}/history?kind=admin", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see("hunter2");

    Ok(())
}

/// An admin who creates an environment, adds, rotates and deletes one key,
/// and then retires the environment leaves a complete audit trail: every
/// step lands in the repository history with its actor and its time, and
/// the entries carry names and counts only — never a value.
#[laravel::test]
async fn managing_an_environment_key_by_key_leaves_a_complete_audit_trail(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    const SECRET_VALUE: &str = "canary-token-9f8e7d6c";
    const FIRST_HOST: &str = "host-one.example";
    const SECOND_HOST: &str = "host-two.example";

    // When: the admin creates the environment holding a secret, then adds,
    // rotates and deletes one key, then retires the environment.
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

    // Then: each step is recorded, in order, and every event carries its
    // actor.
    let events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .order_by(JourneyEvent::id.asc())
        .get()
        .await?;

    let kinds: Vec<&str> = events.iter().map(|event| event.kind.as_str()).collect();

    assert_eq!(
        kinds,
        vec![
            "environment.added",
            "environment.key.added",
            "environment.key.rotated",
            "environment.key.deleted",
            "environment.retired",
        ],
        "creating, adding, rotating, deleting and retiring each leave their own history event"
    );

    for event in &events {
        assert_eq!(
            event.user_id,
            Some(owner.id),
            "every event carries its actor: {}",
            event.summary
        );
    }

    // The entries carry names and counts only — never a value.
    assert!(
        events[0].summary.contains("production"),
        "the creation names the environment: {}",
        events[0].summary
    );
    assert!(
        events[0].summary.contains("1 variables"),
        "the creation names the posted variable count: {}",
        events[0].summary
    );
    for event in &events[1..] {
        assert!(
            event.summary.contains("DEPLOY_HOST"),
            "the key events name the key: {}",
            event.summary
        );
        assert!(
            event.summary.contains("production"),
            "the key events name the environment: {}",
            event.summary
        );
    }
    for event in &events {
        for value in [SECRET_VALUE, FIRST_HOST, SECOND_HOST] {
            assert!(
                !event.summary.contains(value),
                "a value leaked into the history summary: {value} in {}",
                event.summary
            );
        }
    }

    // And the history page shows every event with its kind, actor and
    // time — and never a value.
    let response = app
        .get(format!("/repositories/{}/history?kind=admin", repository.id))
        .acting_as(&owner)
        .await;
    let page = response.assert_ok();

    for kind in [
        "environment.added",
        "environment.key.added",
        "environment.key.rotated",
        "environment.key.deleted",
        "environment.retired",
    ] {
        page.assert_see(kind);
    }
    page.assert_see("Taylor");
    for event in &events {
        let stamp = serde_json::json!(event.created_at).to_string();
        page.assert_see(&stamp);
    }
    page.assert_dont_see(SECRET_VALUE);
    page.assert_dont_see(FIRST_HOST);
    page.assert_dont_see(SECOND_HOST);

    Ok(())
}

/// Mirror changes record history without the token.
#[laravel::test]
async fn mirror_changes_record_history_without_the_token(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/mirrors", repository.id))
        .acting_as(&owner)
        .form([
            ("forge", "github"),
            ("remote", "github.com/tacoda/kiln-demo"),
            ("token", "sekret-mirror-token"),
            ("branch", "main"),
        ])
        .await
        .assert_redirect();

    app.delete(format!("/repositories/{}/mirrors", repository.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .order_by(JourneyEvent::id.asc())
        .get()
        .await?;

    let kinds: Vec<&str> = events.iter().map(|event| event.kind.as_str()).collect();

    assert_eq!(kinds, vec!["mirror.added", "mirror.disabled"]);

    for event in &events {
        assert!(
            !event.summary.contains("sekret-mirror-token"),
            "token leaked: {}",
            event.summary
        );
    }

    assert!(events[0].summary.contains("tacoda/kiln-demo"));

    Ok(())
}

/// Filing an issue and commenting on it write issue events that link to the
/// issue.
#[laravel::test]
async fn issue_actions_record_history_linked_to_the_issue(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&owner)
        .form([("title", "Document the history tab")])
        .await
        .assert_redirect();

    let issue = app::models::Issue::first_where(app::models::Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/issues/{}/comments", issue.id))
        .acting_as(&owner)
        .form([("body", "first!")])
        .await
        .assert_redirect();

    let events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .order_by(JourneyEvent::id.asc())
        .get()
        .await?;

    let kinds: Vec<&str> = events.iter().map(|event| event.kind.as_str()).collect();

    assert_eq!(kinds, vec!["issue.opened", "issue.commented"]);
    assert!(events.iter().all(|event| event.issue_id == Some(issue.id)));

    // The history row links to the issue.
    app.get(format!("/repositories/{}/history?kind=issues", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(&json_href(&format!("/issues/{}", issue.id)));

    Ok(())
}
