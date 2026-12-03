use base64::Engine;
use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

use app::models::{Membership, Repository, Role, User};
use app::support::issue_git_token;

const RECEIVE_PATH: &str = "git-receive-pack";

fn basic_header(token: &str) -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("taylor:{token}"))
    )
}

#[laravel::test]
async fn the_settings_page_mints_a_token_once(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let minted = app.post("/settings/tokens").acting_as(&user).await;

    minted.assert_redirect();

    let mut token = String::new();

    minted.assert_session_where("git_token", |value: String| {
        token = value.clone();
        value.starts_with("kiln_")
    });

    // The page shows the plain token exactly once, and the database holds
    // only the hash.
    app.get("/settings")
        .with_cookies_from(&minted)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see(&token);

    let user = User::find_or_fail(user.id).await?;

    assert!(user.git_token_hash.is_some());
    assert_ne!(user.git_token_hash.as_deref(), Some(token.as_str()));

    Ok(())
}

#[laravel::test]
async fn pushes_without_a_token_get_challenged(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    app::support::create_repository(repository.id).await?;

    app.post(format!("/git/{}/{}", repository.id, RECEIVE_PATH))
        .header("content-type", "application/x-git-receive-pack-request")
        .await
        .assert_status(401)
        .assert_header_present("www-authenticate");

    // Reads stay open.
    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn pushes_with_a_valid_token_land(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let (token, _) = issue_git_token_for(&user).await?;

    let _processes = process::fake().with(
        "git http-backend",
        process::result().output("Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nok"),
    );

    app.post(format!("/git/{}/{}", repository.id, RECEIVE_PATH))
        .header("authorization", basic_header(&token))
        .header("content-type", "application/x-git-receive-pack-request")
        .body("")
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn pushes_with_a_read_only_token_get_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let reader = create!(User {
        name: "Abigail",
        email: "abigail@example.com",
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: reader.id,
        role: Role::Read,
    })
    .await?;

    let (token, _) = issue_git_token_for(&reader).await?;

    app.post(format!("/git/{}/{}", repository.id, RECEIVE_PATH))
        .header("authorization", basic_header(&token))
        .header("content-type", "application/x-git-receive-pack-request")
        .body("")
        .await
        .assert_forbidden();

    Ok(())
}

async fn issue_git_token_for(user: &User) -> laravel::Result<(String, String)> {
    let (token, hash) = issue_git_token()?;

    let mut user = user.clone();

    laravel::model::update!(user { git_token_hash: &hash }).await?;

    Ok((token, hash))
}
