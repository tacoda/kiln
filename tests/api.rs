use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;
use app::support;

#[laravel::test]
async fn the_api_reports_the_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "kiln": env!("CARGO_PKG_VERSION") }));
}

fn token() -> String {
    "kiln_api_test_token".to_owned()
}

async fn user_with_token(name: &str, email: &str) -> laravel::Result<User> {
    let mut user = create!(User {
        name: name.to_owned(),
        email: email.to_owned(),
        password: "password",
    })
    .await?;

    laravel::model::update!(user {
        git_token_hash: support::git_token_hash(&token()),
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn the_api_lists_the_token_holders_repositories(app: Application) -> laravel::Result<()> {
    let user = user_with_token("Taylor", "taylor@example.com").await?;

    let repository = create!(app::models::Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    // Bearer token in, JSON out.
    app.get("/api/repositories")
        .header("authorization", format!("Bearer {}", token()))
        .await
        .assert_ok()
        .assert_json_path(
            "repositories",
            json!([
                { "id": repository.id, "name": "kiln-demo", "description": serde_json::Value::Null },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn the_api_refuses_a_bad_token(app: Application) -> laravel::Result<()> {
    app.get("/api/repositories")
        .header("authorization", "Bearer not-a-kiln-token")
        .await
        .assert_status(401);

    // No token at all is refused the same way.
    app.get("/api/repositories").await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn the_api_shows_a_firing_and_its_steps(app: Application) -> laravel::Result<()> {
    let user = user_with_token("Taylor", "taylor@example.com").await?;

    let repository = create!(app::models::Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let build = create!(app::models::Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "abc123def456".to_owned(),
        status: app::models::BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    create!(app::models::BuildStep {
        build: &build,
        name: "cargo test".to_owned(),
        status: app::models::StepStatus::Succeeded,
    })
    .await?;

    app.get(format!("/api/builds/{}", build.id))
        .header("authorization", format!("Bearer {}", token()))
        .await
        .assert_ok()
        .assert_json_path("build.status", json!("succeeded"))
        .assert_json_path(
            "build.steps",
            json!([
                { "name": "cargo test", "status": "succeeded" },
            ]),
        );

    // Another user's token can't read it.
    let stranger_token = "kiln_stranger_token".to_owned();
    let mut stranger = create!(User {
        name: "Stranger".to_owned(),
        email: "stranger@example.com".to_owned(),
        password: "password",
    })
    .await?;

    laravel::model::update!(stranger {
        git_token_hash: support::git_token_hash(&stranger_token),
    })
    .await?;

    app.get(format!("/api/builds/{}", build.id))
        .header("authorization", format!("Bearer {stranger_token}"))
        .await
        .assert_client_error();

    Ok(())
}
