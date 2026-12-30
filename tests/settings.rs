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
        archived: false,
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

    // Reads are token-authenticated the same way.
    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .await
        .assert_status(401)
        .assert_header_present("www-authenticate");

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
        archived: false,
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
        archived: false,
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

#[laravel::test]
async fn agent_capabilities_are_managed_from_the_settings_page(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/settings/agents")
        .acting_as(&user)
        .form([
            ("tools[]", "read_file"),
            ("tools[]", "run_command"),
            ("mcp_servers", "# docs server\ndocs https://mcp.example.com/mcp\n"),
        ])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;

    let config = app::support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.tools, vec!["read_file".to_owned(), "run_command".to_owned()]);
    assert_eq!(config.mcp_servers.len(), 1);
    assert_eq!(config.mcp_servers[0].name, "docs");
    assert_eq!(config.mcp_servers[0].url, "https://mcp.example.com/mcp");
    assert!(config.mcp_servers[0].enabled);

    // The page shows the saved configuration.
    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("mcp.example.com");

    // A malformed server line is rejected.
    app.post("/settings/agents")
        .acting_as(&user)
        .form([("mcp_servers", "docs not-a-url")])
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn agent_skills_are_installed_from_a_local_directory(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // A skill source on disk: a directory with a SKILL.md.
    let source = "storage/app/test-skill-src/review";
    tokio::fs::create_dir_all(source).await?;
    tokio::fs::write(
        format!("{source}/SKILL.md"),
        "# Review skill\nAlways check the tests.\n",
    )
    .await?;

    app.post("/settings/agent-skills")
        .acting_as(&user)
        .form([("name", "review"), ("source", source)])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = app::support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.skills.len(), 1);
    assert_eq!(config.skills[0].name, "review");
    assert!(config.skills[0].enabled);

    // The skill's files were copied into storage.
    let skill = &config.skills[0];
    let instructions = skill.instructions(user.id).await?;

    assert!(instructions.contains("Always check the tests."));

    // A source without a SKILL.md is rejected and leaves nothing behind.
    let empty = "storage/app/test-skill-src/empty";
    tokio::fs::create_dir_all(empty).await?;

    app.post("/settings/agent-skills")
        .acting_as(&user)
        .form([("name", "empty"), ("source", empty)])
        .await
        .assert_status(422);

    // Removing the skill drops it from the config and the disk.
    app.post("/settings/agent-skills/delete")
        .acting_as(&user)
        .form([("name", "review")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = app::support::AgentConfig::for_user(user.agent_config.as_ref());

    assert!(config.skills.is_empty());
    assert!(tokio::fs::metadata(skill.dir(user.id)).await.is_err());

    Ok(())
}

#[laravel::test]
async fn agent_plugins_are_installed_from_a_package_directory(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let source = "storage/app/test-plugin-src/release-kit";
    tokio::fs::create_dir_all(source).await?;
    tokio::fs::write(
        format!("{source}/kiln.agent-plugin.json"),
        r#"{
            "name": "release-kit",
            "version": "1.2.0",
            "description": "Release helpers",
            "instructions": "INSTRUCTIONS.md",
            "mcp_servers": [{ "name": "release", "url": "https://release.example.com/mcp" }]
        }"#,
    )
    .await?;
    tokio::fs::write(format!("{source}/INSTRUCTIONS.md"), "Cut releases with care.\n").await?;

    app.post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", source)])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = app::support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.plugins.len(), 1);
    assert_eq!(config.plugins[0].name, "release-kit");
    assert_eq!(config.plugins[0].version, "1.2.0");
    assert!(config.plugins[0].enabled);

    // The manifest and instructions are readable from storage.
    let manifest = config.plugins[0].manifest(user.id).await?;

    assert_eq!(manifest.mcp_servers[0].name, "release");
    assert_eq!(
        config.plugins[0].instructions(user.id).await?.as_deref(),
        Some("Cut releases with care.\n")
    );

    // A package without a manifest is rejected.
    let empty = "storage/app/test-plugin-src/empty";
    tokio::fs::create_dir_all(empty).await?;

    app.post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", empty)])
        .await
        .assert_status(422);

    // Removing drops the config entry and the files.
    app.post("/settings/agent-plugins/delete")
        .acting_as(&user)
        .form([("name", "release-kit")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = app::support::AgentConfig::for_user(user.agent_config.as_ref());

    assert!(config.plugins.is_empty());

    Ok(())
}
