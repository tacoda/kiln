use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, ChangeRequest};

mod common;

#[laravel::test]
async fn the_builder_writes_a_workflow_through_a_change_request(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    let toml = r#"name = "Nightly"
on = ["manual"]

[jobs.build]
steps = [
    { run = "echo nightly" },
]
"#;

    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("name", "nightly"), ("toml", toml)])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(change_request.title, "Add workflow: nightly");
    assert_eq!(change_request.state, app::models::ChangeRequestState::Open);

    let files = app::support::workflow_files(repository.id, &change_request.head_branch).await?;
    assert!(files.iter().any(|(path, _)| path == ".kiln/workflows/nightly.toml"));

    let build = Build::first_where(Build::branch.eq(&change_request.head_branch))
        .await?
        .unwrap();
    assert_eq!(build.status, BuildStatus::Succeeded);

    Ok(())
}

#[laravel::test]
async fn the_builder_refuses_invalid_toml(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("name", "broken"), ("toml", "this is not toml = [")])
        .await
        .assert_status(409);

    assert!(
        ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
            .await?
            .is_none()
    );

    Ok(())
}
