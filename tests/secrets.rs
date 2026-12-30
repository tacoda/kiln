use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ChangeRequest, ConsoleRun, Environment, JourneyEvent, Membership, Role, User};

mod common;

/// Seeds a second account that is a write-role member of `repository` — not
/// its owner, not an admin — the role the admin-only promise refuses.
async fn write_member(repository: &app::models::Repository, name: &str) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role: Role::Write,
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn a_worktree_command_does_not_inherit_the_app_environment(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Console environment")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/files/console", change_request.id))
        .acting_as(&owner)
        .form([("command", "env")])
        .await
        .assert_redirect();

    let run = ConsoleRun::first_where(ConsoleRun::change_request_id.eq(change_request.id))
        .await?
        .unwrap();

    let output = run.output.unwrap_or_default();

    assert!(!output.contains("APP_KEY="), "APP_KEY leaked: {output}");
    assert!(!output.contains("DATABASE_URL="), "DATABASE_URL leaked: {output}");
    assert!(output.contains("PATH="), "the shell still needs PATH");

    Ok(())
}

#[laravel::test]
async fn a_missing_worktree_renders_a_recoverable_page(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Missing worktree")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    tokio::fs::remove_dir_all(app::support::worktree_dir_of(&change_request))
        .await
        .ok();

    app.get(format!("/change-requests/{}/files", change_request.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""worktree_missing":true"#);

    Ok(())
}

/// A write-role member posting a new environment is refused with 403: no
/// environment row and no history event may exist afterwards.
#[laravel::test]
async fn a_write_member_cannot_create_an_environment_and_nothing_is_recorded(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let member = write_member(&repository, "Abigail").await?;

    let environments_before = Environment::query()
        .filter(Environment::repository_id.eq(repository.id))
        .count()
        .await?;
    let events_before = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .count()
        .await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&member)
        .form([
            ("name", "production"),
            ("variables", "secret:API_KEY=hunter2\nDEPLOY_HOST=target.example"),
        ])
        .await
        .assert_forbidden();

    assert_eq!(
        Environment::query()
            .filter(Environment::repository_id.eq(repository.id))
            .count()
            .await?,
        environments_before,
        "a refused create must leave no environment row behind (expected {environments_before} rows, found a different count)"
    );
    assert_eq!(
        JourneyEvent::query()
            .filter(JourneyEvent::repository_id.eq(repository.id))
            .count()
            .await?,
        events_before,
        "a refused create must record no history event (expected {events_before} events, found a different count)"
    );

    Ok(())
}

/// A write-role member retiring an existing environment is refused with 403:
/// the environment and its variables stay exactly as they were, and no new
/// history event is recorded.
#[laravel::test]
async fn a_write_member_cannot_retire_an_environment_and_the_target_stays_on_record(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "production"), ("variables", "DEPLOY_HOST=target.example")])
        .await
        .assert_redirect();

    let member = write_member(&repository, "Abigail").await?;

    let events_before = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .count()
        .await?;

    app.delete(format!("/repositories/{}/environments", repository.id))
        .acting_as(&member)
        .form([("name", "production")])
        .await
        .assert_forbidden();

    let environment = Environment::first_where(Environment::repository_id.eq(repository.id))
        .await?
        .expect("a refused retire must not delete the environment row");

    assert_eq!(environment.name, "production", "the environment keeps its name");

    let entries = environment.entries();
    let names: Vec<&str> = entries.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["DEPLOY_HOST"],
        "a refused retire must leave every stored variable untouched"
    );

    assert_eq!(
        JourneyEvent::query()
            .filter(JourneyEvent::repository_id.eq(repository.id))
            .count()
            .await?,
        events_before,
        "a refused retire must record no history event (expected {events_before} events, found a different count)"
    );

    Ok(())
}

/// A write-role member opening the repository page and the workflow builder
/// is offered neither the deploy-target controls nor the deploy-gate field:
/// the page data the controls are keyed on says `can_write` true but
/// `can_admin` false, while the owner's pages say `can_admin` true.
#[laravel::test]
async fn a_write_member_is_not_offered_the_deploy_target_or_deploy_gate_controls(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;
    let member = write_member(&repository, "Abigail").await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .equals("can_write", true)
        .equals("can_admin", false);

    app.get(format!("/repositories/{}/workflows/new", repository.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Workflows/New")
        .equals("can_admin", false);

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .equals("can_admin", true);

    app.get(format!("/repositories/{}/workflows/new", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Workflows/New")
        .equals("can_admin", true);

    Ok(())
}
