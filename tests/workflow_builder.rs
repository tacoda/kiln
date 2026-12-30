use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, ChangeRequest, Membership, Role, User};

mod common;

const CI_TOML: &str = r#"name = "CI"
on = ["push", "change_request"]

[jobs.build]
steps = [{ run = "echo building" }]
"#;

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

#[laravel::test]
async fn the_edit_page_prefills_from_the_parsed_file_on_the_default_branch(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    let response = app
        .get(format!(
            "/repositories/{}/workflows/edit/.kiln/workflows/ci.toml",
            repository.id
        ))
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.component("Workflows/Edit")
        .equals("path", ".kiln/workflows/ci.toml")
        .equals("name", "ci")
        .equals("raw", CI_TOML)
        .equals("workflow.name", "CI")
        .has("workflow.jobs.build");

    // A representable file opens in form mode: no unrepresentable reason.
    assert!(
        page.page()
            .props
            .get("unrepresentable")
            .is_none_or(|value| value.is_null())
    );
    assert!(page.page().props.get("parse_error").is_none_or(|value| value.is_null()));

    Ok(())
}

#[laravel::test]
async fn editing_an_existing_workflow_updates_that_exact_file(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    let updated = r#"name = "CI"
on = ["push"]

[jobs.build]
steps = [{ run = "echo updated" }]
"#;

    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/ci.toml"), ("toml", updated)])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // The change request describes the update and touches exactly the
    // existing file — no new workflow file appears.
    assert_eq!(change_request.title, "Update workflow: ci");
    assert!(
        change_request
            .body
            .as_deref()
            .is_some_and(|body| body.contains("Updates `.kiln/workflows/ci.toml`"))
    );

    let files = app::support::workflow_files(repository.id, &change_request.head_branch).await?;
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, ".kiln/workflows/ci.toml");

    // The saved bytes parse to exactly the posted workflow.
    let posted = app::workflows::definition::parse(".kiln/workflows/ci.toml", updated)?;
    let saved = app::workflows::definition::parse(".kiln/workflows/ci.toml", &files[0].1)?;
    assert_eq!(serde_json::to_value(&posted)?, serde_json::to_value(&saved)?);

    let build = Build::first_where(Build::branch.eq(&change_request.head_branch))
        .await?
        .unwrap();
    assert_eq!(build.status, BuildStatus::Succeeded);

    Ok(())
}

#[laravel::test]
async fn editing_with_invalid_raw_toml_is_refused_and_creates_no_change_request(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/ci.toml"), ("toml", "on = [")])
        .await
        .assert_status(409);

    assert!(
        ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
            .await?
            .is_none()
    );

    // The file on the default branch is untouched.
    let files = app::support::workflow_files(repository.id, "main").await?;
    assert_eq!(files, vec![(".kiln/workflows/ci.toml".to_owned(), CI_TOML.to_owned())]);

    Ok(())
}

#[laravel::test]
async fn the_store_refuses_paths_outside_safe_workflow_files(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    for bad in [
        ".kiln/workflows/../evil.toml",
        "src/main.rs",
        ".kiln/other/ci.toml",
        ".kiln/workflows/Bad_Name.toml",
        ".kiln/workflows/.toml",
        "/etc/passwd",
    ] {
        app.post(format!("/repositories/{}/workflows", repository.id))
            .acting_as(&owner)
            .form([("path", bad), ("toml", CI_TOML)])
            .await
            .assert_status(409);
    }

    // Name and path together, or neither, are refused too.
    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("name", "ci"), ("path", ".kiln/workflows/ci.toml"), ("toml", CI_TOML)])
        .await
        .assert_status(409);

    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("toml", CI_TOML)])
        .await
        .assert_status(409);

    assert!(
        ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn the_edit_page_refuses_unsafe_paths_and_missing_files(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    app.get(format!("/repositories/{}/workflows/edit/src/evil.toml", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    app.get(format!(
        "/repositories/{}/workflows/edit/.kiln/workflows/../ci.toml",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_status(409);

    // A safe-shaped path that doesn't exist is a 404.
    app.get(format!(
        "/repositories/{}/workflows/edit/.kiln/workflows/nope.toml",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn a_read_member_cannot_open_or_save_the_builder(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    let reader = create!(User {
        name: "Reader".to_owned(),
        email: "reader@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: reader.id,
        role: Role::Read,
    })
    .await?;

    app.get(format!("/repositories/{}/workflows/new", repository.id))
        .acting_as(&reader)
        .await
        .assert_status(403);

    app.get(format!(
        "/repositories/{}/workflows/edit/.kiln/workflows/ci.toml",
        repository.id
    ))
    .acting_as(&reader)
    .await
    .assert_status(403);

    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&reader)
        .form([("path", ".kiln/workflows/ci.toml"), ("toml", CI_TOML)])
        .await
        .assert_status(403);

    app.post(format!("/repositories/{}/workflows", repository.id))
        .acting_as(&owner)
        .form([("name", "ok"), ("toml", CI_TOML)])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_file_with_a_shape_the_form_cannot_represent_opens_in_raw_mode(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    let weird = r#"name = "Weird"
on = ["push"]

[jobs.build]
steps = [{ uses = "actions/checkout", with = { version = "v4" } }]
"#;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/weird.toml", weird)]).await?;

    let response = app
        .get(format!(
            "/repositories/{}/workflows/edit/.kiln/workflows/weird.toml",
            repository.id
        ))
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.component("Workflows/Edit").has("workflow");

    let reason = page
        .page()
        .props
        .get("unrepresentable")
        .and_then(|value| value.as_str());
    assert!(
        reason.is_some_and(|reason| reason.contains("actions/checkout")),
        "expected the unrepresentable reason to name the uses, got: {reason:?}"
    );

    Ok(())
}

#[laravel::test]
async fn a_file_that_does_not_parse_opens_in_raw_mode_with_its_error(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/broken.toml", "on = [")]).await?;

    let response = app
        .get(format!(
            "/repositories/{}/workflows/edit/.kiln/workflows/broken.toml",
            repository.id
        ))
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.component("Workflows/Edit");

    assert!(page.page().props.get("workflow").is_none_or(|value| value.is_null()));

    let error = page.page().props.get("parse_error").and_then(|value| value.as_str());
    assert!(
        error.is_some_and(|error| error.contains(".kiln/workflows/broken.toml")),
        "expected the parse error to name the file, got: {error:?}"
    );

    Ok(())
}
