use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{
    Build, BuildStatus, ChangeRequest, ChangeRequestState, Membership, Notification, Repository, Role, User,
};

mod common;

/// Adds a user as a member of a repository, the way a collaborator joins.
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

/// Stores an open change request row on the given branch, as the open action
/// does, without its git side effects — the home reads rows.
async fn open_change(
    repository: &Repository,
    author: &User,
    number: i64,
    title: &str,
    head_branch: &str,
) -> laravel::Result<ChangeRequest> {
    create!(ChangeRequest {
        repository: repository,
        user_id: author.id,
        number,
        title: title.to_owned(),
        body: None,
        head_branch: head_branch.to_owned(),
        base_branch: "main".to_owned(),
        state: ChangeRequestState::Open,
    })
    .await
}

/// Records a firing on a branch.
async fn firing(repository: &Repository, branch: &str, status: BuildStatus) -> laravel::Result<Build> {
    create!(Build {
        repository: repository,
        branch: branch.to_owned(),
        sha: "0123456789abcdef".to_owned(),
        status,
        trigger: "change_request".to_owned(),
        inputs: None,
    })
    .await
}

/// Finds the item carrying the given field value in an array prop.
fn find_item<'a>(items: &'a [serde_json::Value], field: &str, value: &str) -> &'a serde_json::Value {
    items
        .iter()
        .find(|item| item[field] == value)
        .unwrap_or_else(|| panic!("no item with {field} `{value}` in {items:?}"))
}

#[laravel::test]
async fn a_returning_user_sees_open_changes_then_repositories_then_unread_notifications_in_that_order(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let member = add_member(&repository, "Abigail", Role::Write).await?;

    let change = open_change(&repository, &member, 1, "Fix the thing", "feature/fix").await?;
    common::seed_branch(&repository, "feature/fix").await?;
    firing(&repository, "feature/fix", BuildStatus::Succeeded).await?;
    app::actions::record_journey(
        &repository,
        "firing.passed",
        "the firing passed",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;

    let response = app.get("/").acting_as(&member).await;
    response.assert_ok();

    let page = response.assert_inertia();
    page.component("Dashboard").url("/");

    // The sections arrive in body order: open changes, then repositories,
    // then unread notifications.
    let keys: Vec<&str> = page.page().props.keys().map(String::as_str).collect();
    let position = |key: &str| {
        keys.iter()
            .position(|candidate| *candidate == key)
            .unwrap_or_else(|| panic!("the home payload has no `{key}` section: {keys:?}"))
    };
    assert!(
        position("change_requests") < position("repositories")
            && position("repositories") < position("notification_items"),
        "the home sections come in body order — open changes, then repositories, then unread notifications — but the payload order is {keys:?}"
    );

    Ok(())
}

#[laravel::test]
async fn the_home_lists_open_changes_with_their_latest_check_state_and_repositories_with_open_change_counts_for_an_owner_and_a_member(
    app: Application,
) -> laravel::Result<()> {
    // Taylor owns kiln-demo; Abigail is a member there and owns her own
    // project; Mallory's project is one Abigail cannot read.
    let (mut kiln_demo, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    update!(kiln_demo {
        description: Some("The demo repository".to_owned())
    })
    .await?;
    let (abigail_project, _sha) = common::seed_repository("Abigail", "abigail-project").await?;
    let abigail = abigail_project.user().first_or_fail().await?;
    let taylor = kiln_demo.user().first_or_fail().await?;
    create!(Membership {
        repository_id: kiln_demo.id,
        user_id: abigail.id,
        role: Role::Write,
    })
    .await?;
    let (private_project, _sha) = common::seed_repository("Mallory", "secret-project").await?;
    let mallory = private_project.user().first_or_fail().await?;

    // An open change on a seeded branch with an older failed firing and a
    // newer passing one; a decided change; changes in Abigail's own project
    // and in a repository she cannot read.
    common::seed_branch(&kiln_demo, "feature/fix").await?;
    let fix = open_change(&kiln_demo, &abigail, 1, "Fix the thing", "feature/fix").await?;
    let stale_run = firing(&kiln_demo, "feature/fix", BuildStatus::Failed).await?;
    let latest_run = firing(&kiln_demo, "feature/fix", BuildStatus::Succeeded).await?;
    create!(ChangeRequest {
        repository: &kiln_demo,
        user_id: taylor.id,
        number: 2,
        title: "Already decided".to_owned(),
        body: None,
        head_branch: "feature/old".to_owned(),
        base_branch: "main".to_owned(),
        state: ChangeRequestState::Closed,
    })
    .await?;
    open_change(&abigail_project, &abigail, 1, "Abigail's change", "feature/hers").await?;
    open_change(
        &private_project,
        &mallory,
        1,
        "Mallory's private change",
        "feature/private",
    )
    .await?;

    let response = app.get("/").acting_as(&abigail).await;
    response.assert_ok();

    let page = response.assert_inertia();
    page.component("Dashboard")
        .url("/")
        .has_count("change_requests", 2)
        .has_count("repositories", 2);

    // Open changes across the readable repositories, each with its title,
    // repository, branch, state, link and latest check state.
    let changes = page
        .prop("change_requests")
        .expect("the open changes section is in the payload")
        .as_array()
        .expect("the open changes section is a list")
        .clone();

    let fix_item = find_item(&changes, "title", "Fix the thing");
    assert_eq!(
        fix_item["repository"]["name"], "kiln-demo",
        "the open change names its repository: {fix_item}"
    );
    assert_eq!(
        fix_item["head_branch"], "feature/fix",
        "the open change names its branch: {fix_item}"
    );
    assert_eq!(
        fix_item["state"], "open",
        "the open change carries its state: {fix_item}"
    );
    assert_eq!(
        fix_item["link"],
        format!("/change-requests/{}", fix.id),
        "the open change carries its link: {fix_item}"
    );
    let stale_run_id = stale_run.id;
    assert_eq!(
        fix_item["latest_check"]["id"], latest_run.id,
        "the latest check state is the newest firing on the change's branch, not the older one #{stale_run_id}: {fix_item}"
    );
    assert_eq!(
        fix_item["latest_check"]["status"], "succeeded",
        "the latest check state carries the firing's status: {fix_item}"
    );

    let own_item = find_item(&changes, "title", "Abigail's change");
    assert_eq!(own_item["repository"]["name"], "abigail-project");
    assert!(
        own_item.get("latest_check").is_some(),
        "a change with no firing yet still carries its latest check state: {own_item}"
    );
    assert!(
        own_item["latest_check"].is_null(),
        "a change with no firing yet has an empty latest check state: {own_item}"
    );

    // Decided changes and changes in unreadable repositories stay off the home.
    assert!(
        changes
            .iter()
            .all(|item| item["title"] != "Already decided" && item["title"] != "Mallory's private change"),
        "only open changes of readable repositories are listed: {changes:?}"
    );

    // Repositories with name, description, open-change count and link.
    let repositories = page
        .prop("repositories")
        .expect("the repositories section is in the payload")
        .as_array()
        .expect("the repositories section is a list")
        .clone();

    let kiln_item = find_item(&repositories, "name", "kiln-demo");
    assert_eq!(
        kiln_item["description"], "The demo repository",
        "the repository carries its description: {kiln_item}"
    );
    assert_eq!(
        kiln_item["link"],
        format!("/repositories/{}", kiln_demo.id),
        "the repository carries its link: {kiln_item}"
    );
    assert_eq!(
        kiln_item["open_change_count"], 1,
        "the open-change count counts open changes only, not the decided one: {kiln_item}"
    );

    let project_item = find_item(&repositories, "name", "abigail-project");
    assert_eq!(
        project_item["link"],
        format!("/repositories/{}", abigail_project.id),
        "the repository carries its link: {project_item}"
    );
    assert_eq!(
        project_item["open_change_count"], 1,
        "the open-change count is on the repository: {project_item}"
    );
    assert!(
        repositories.iter().all(|item| item["name"] != "secret-project"),
        "a repository the user cannot read stays off the home: {repositories:?}"
    );

    Ok(())
}

#[laravel::test]
async fn a_new_user_gets_the_home_with_empty_sections_and_no_journey_feed(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Newcomer".to_owned(),
        email: "newcomer@example.com".to_owned(),
        password: "password",
    })
    .await?;

    // The new user's empty home: every section present but empty, ready for
    // the three-step-loop empty state, and no journey feed behind it.
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .url("/")
        .has_count("repositories", 0)
        .has_count("change_requests", 0)
        .has_count("notification_items", 0)
        .missing("journey");

    Ok(())
}

#[laravel::test]
async fn the_home_carries_no_journey_feed_while_the_journey_record_itself_is_kept(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app::actions::record_journey(
        &repository,
        "repository.created",
        "the kiln set up the repository",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;

    let response = app.get("/").acting_as(&owner).await;
    response.assert_ok();
    // No journey feed and none of its data behind the page.
    response.assert_dont_see("the kiln set up the repository");
    response
        .assert_inertia()
        .component("Dashboard")
        .has("repositories")
        .missing("journey");

    // The event record itself is untouched: it still lands in the journey log.
    let events = app::models::JourneyEvent::query()
        .filter(app::models::JourneyEvent::repository_id.eq(repository.id))
        .get()
        .await?;
    assert_eq!(
        events.len(),
        1,
        "the journey record is still written even though the home no longer feeds on it: {events:?}"
    );

    Ok(())
}

#[laravel::test]
async fn unread_notifications_are_listed_most_recent_first_each_linked_to_its_target_when_one_exists(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    // An admin member: the no-target note below reaches owner and admins.
    let member = add_member(&repository, "Abigail", Role::Admin).await?;

    let change = open_change(&repository, &member, 1, "Fix the thing", "feature/fix").await?;
    let run = firing(&repository, "feature/fix", BuildStatus::Failed).await?;

    // Three unread events for the member — one per target kind — plus one
    // already-read event that must stay off the home.
    app::actions::record_journey(
        &repository,
        "change_request.opened",
        "opened the change",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;
    app::actions::record_journey(
        &repository,
        "firing.failed",
        "the firing failed",
        None,
        Some(&run),
        None,
        Some(&owner),
    )
    .await?;
    app::actions::record_journey(
        &repository,
        "note.added",
        "a note without a target",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;
    let read_event = app::actions::record_journey(
        &repository,
        "change_request.closed",
        "closed the change",
        Some(&change),
        None,
        None,
        Some(&owner),
    )
    .await?;

    let mut notification = Notification::first_where(
        Notification::user_id.eq(member.id) & Notification::journey_event_id.eq(read_event.id),
    )
    .await?
    .expect("the read event notified the member");
    app::actions::mark_read(&mut notification).await?;

    let response = app.get("/").acting_as(&member).await;
    response.assert_ok();

    let page = response.assert_inertia();
    page.component("Dashboard").has_count("notification_items", 3);

    let notifications = page
        .prop("notification_items")
        .expect("the unread notifications section is in the payload")
        .as_array()
        .expect("the unread notifications section is a list")
        .clone();

    // Most recent first, unread only.
    let summaries: Vec<&str> = notifications
        .iter()
        .map(|item| {
            item["journey_event"]["summary"]
                .as_str()
                .expect("each notification carries its event summary")
        })
        .collect();
    assert_eq!(
        summaries,
        ["a note without a target", "the firing failed", "opened the change"],
        "the most recent unread notifications come first and the read one stays off: {notifications:?}"
    );
    assert!(
        notifications.iter().all(|item| item["read_at"].is_null()),
        "only unread notifications are listed: {notifications:?}"
    );

    // Each item links to its target; one without a target links to the
    // repository history the event is logged in.
    assert_eq!(
        notifications[0]["link"],
        format!("/repositories/{}/history", repository.id),
        "a notification without a target links to the history: {}",
        notifications[0]
    );
    assert_eq!(
        notifications[1]["link"],
        format!("/builds/{}", run.id),
        "a notification about a firing links to that build: {}",
        notifications[1]
    );
    assert_eq!(
        notifications[2]["link"],
        format!("/change-requests/{}", change.id),
        "a notification about a change links to that change request: {}",
        notifications[2]
    );

    Ok(())
}
