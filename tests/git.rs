use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{Membership, Repository, Role, User};
use app::support;

fn token() -> String {
    "kiln_git_test_token".to_owned()
}

fn basic_header() -> String {
    basic_header_for(&token())
}

fn basic_header_for(value: &str) -> String {
    use base64::Engine;
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("taylor:{value}"))
    )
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
async fn the_git_bridge_challenges_an_unauthenticated_read(app: Application) -> laravel::Result<()> {
    let user = user_with_token("Taylor", "taylor@example.com").await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .await
        .assert_status(401);

    // A token that belongs to nobody is refused the same way.
    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .header("authorization", "Basic bm90LWFuYXV0aGVudGljYXRlZC10b2tlbg==")
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn the_git_bridge_advertises_upload_pack_to_a_token_holder(app: Application) -> laravel::Result<()> {
    let user = user_with_token("Taylor", "taylor@example.com").await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .header("authorization", basic_header())
        .await
        .assert_ok()
        .assert_header("content-type", "application/x-git-upload-pack-advertisement");

    Ok(())
}

#[laravel::test]
async fn the_git_bridge_refuses_a_stranger_without_membership(app: Application) -> laravel::Result<()> {
    let user = user_with_token("Taylor", "taylor@example.com").await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let stranger_token = "kiln_stranger_git_token".to_owned();
    let mut stranger = create!(User {
        name: "Stranger",
        email: "stranger@example.com",
        password: "password",
    })
    .await?;

    laravel::model::update!(stranger {
        git_token_hash: support::git_token_hash(&stranger_token),
    })
    .await?;

    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .header("authorization", basic_header_for(&stranger_token))
        .await
        .assert_client_error();

    // A member with read access gets through.
    create!(Membership {
        repository_id: repository.id,
        user_id: stranger.id,
        role: Role::Read,
    })
    .await?;

    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .header("authorization", basic_header_for(&stranger_token))
        .await
        .assert_ok();

    Ok(())
}
