use laravel::model::create;
use laravel::process;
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
        archived: false,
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
        archived: false,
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
        archived: false,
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

#[laravel::test]
async fn a_direct_push_to_the_default_branch_is_refused_and_other_branches_accept_pushes(
    app: Application,
) -> laravel::Result<()> {
    let user = user_with_token("Taylor", "taylor@example.com").await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role: Role::Write,
    })
    .await?;

    // A receive-pack body updating the default branch's ref is refused (403)
    // before git http-backend runs.
    let line = format!(
        "{} {} refs/heads/main\0 report-status\n",
        "a".repeat(40),
        "b".repeat(40)
    );
    let body = format!("{:04x}{line}0000", line.len() + 4);

    // git is faked so the bridge never shells out; the default branch reads as
    // "main" so only a refs/heads/main update is refused.
    let _processes = process::fake()
        .with("git symbolic-ref *", process::result().output("main\n"))
        .with(
            "git http-backend",
            process::result().output("Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nok"),
        )
        .with("git *", process::result().output(""));

    app.post(format!("/git/{}/git-receive-pack", repository.id))
        .header("authorization", basic_header())
        .header("content-type", "application/x-git-receive-pack-request")
        .body(body)
        .await
        .assert_forbidden();

    // A push to any other branch is not refused by kiln; it bridges to git.
    let other = format!("{} {} refs/heads/feature/x\n", "a".repeat(40), "b".repeat(40));
    let body2 = format!("{:04x}{other}0000", other.len() + 4);

    app.post(format!("/git/{}/git-receive-pack", repository.id))
        .header("authorization", basic_header())
        .header("content-type", "application/x-git-receive-pack-request")
        .body(body2)
        .await
        .assert_ok();

    Ok(())
}
