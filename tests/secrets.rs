use laravel::testing::prelude::*;

use app::models::{ChangeRequest, ConsoleRun};

mod common;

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
