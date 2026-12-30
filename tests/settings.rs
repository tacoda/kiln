//! Public oracle for the settings page, extended for the S2 observation:
//! a signed-in user changes their password from Settings (promise P1).
//!
//! Stimuli enter only through the declared boundary POST /settings/password
//! (authenticated web) plus the public login page used to observe the stored
//! credential and session effects. Payload positions used, citing the S2
//! DESIGN records: O1 the form fields current_password / password /
//! password_confirmation of POST /settings/password (wire, same-deployable,
//! per the S2 password-validation-rules agreement and decision D8); O2 the
//! stored credential, observed only through POST /login (never read from the
//! database); O3 the two sessions of one user — the session that submits the
//! change (kept) and a second active session (a guest afterwards), observed
//! through GET / with each login response's cookies; O4 the inline field
//! errors on current_password / password in the response error bag.

mod common;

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

/// S2 oracle (O1/O4): a password change with the wrong current password is
/// refused with an inline error on the current-password field, and the
/// stored credential is unchanged.
#[laravel::test]
async fn a_signed_in_user_cannot_change_password_with_the_wrong_current_password(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "current-password",
    })
    .await?;

    let session = common::sign_in(&app, "taylor@example.com", "current-password").await;
    session.assert_redirect();

    let refused = common::change_password(
        &app,
        &session,
        "not-the-current-password",
        "new-password-1",
        "new-password-1",
    )
    .await;

    refused.assert_invalid(&["current_password"]);

    // Nothing changed: the old password still signs in, the attempted new
    // one does not.
    let old_still_works = common::sign_in(&app, "taylor@example.com", "current-password").await;
    old_still_works.assert_redirect();
    app.get("/")
        .with_cookies_from(&old_still_works)
        .await
        .assert_authenticated_as(&user);

    let new_does_not_work = common::sign_in(&app, "taylor@example.com", "new-password-1").await;
    app.get("/")
        .with_cookies_from(&new_does_not_work)
        .await
        .assert_guest();

    Ok(())
}

/// S2 oracle (O1/O4): a new password that breaks the registration password
/// rules (shorter than 8 characters) is refused with an inline error on the
/// password field, and the stored credential is unchanged.
#[laravel::test]
async fn a_signed_in_user_cannot_change_password_to_a_too_short_one(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "current-password",
    })
    .await?;

    let session = common::sign_in(&app, "taylor@example.com", "current-password").await;
    session.assert_redirect();

    let refused = common::change_password(&app, &session, "current-password", "short", "short").await;

    refused.assert_invalid(&["password"]);

    // Nothing changed: the old password still signs in, the short one does not.
    let old_still_works = common::sign_in(&app, "taylor@example.com", "current-password").await;
    old_still_works.assert_redirect();
    app.get("/")
        .with_cookies_from(&old_still_works)
        .await
        .assert_authenticated_as(&user);

    let short_does_not_work = common::sign_in(&app, "taylor@example.com", "short").await;
    app.get("/")
        .with_cookies_from(&short_does_not_work)
        .await
        .assert_guest();

    Ok(())
}

/// S2 oracle (O1/O4): a new password that is not repeated in the confirmation
/// field is refused with an inline error on the password field, and the
/// stored credential is unchanged.
#[laravel::test]
async fn a_signed_in_user_must_repeat_the_new_password_to_change_it(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "current-password",
    })
    .await?;

    let session = common::sign_in(&app, "taylor@example.com", "current-password").await;
    session.assert_redirect();

    let refused = common::change_password(
        &app,
        &session,
        "current-password",
        "new-password-1",
        "new-password-2",
    )
    .await;

    refused.assert_invalid(&["password"]);

    // Nothing changed: the old password still signs in, the unconfirmed new
    // one does not.
    let old_still_works = common::sign_in(&app, "taylor@example.com", "current-password").await;
    old_still_works.assert_redirect();
    app.get("/")
        .with_cookies_from(&old_still_works)
        .await
        .assert_authenticated_as(&user);

    let unconfirmed_does_not_work = common::sign_in(&app, "taylor@example.com", "new-password-1").await;
    app.get("/")
        .with_cookies_from(&unconfirmed_does_not_work)
        .await
        .assert_guest();

    Ok(())
}

/// S2 oracle (O1/O2/O3): a valid password change redirects, keeps the
/// session that submitted it signed in, makes the user's other active
/// session a guest on its next request, and replaces the credential — the
/// old password no longer signs in and the new one does.
#[laravel::test]
async fn a_signed_in_user_changes_password_and_their_other_sessions_are_revoked(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "current-password",
    })
    .await?;

    // Two active sessions for the same user: this browser and another device.
    let first = common::sign_in(&app, "taylor@example.com", "current-password").await;
    first.assert_redirect();
    let second = common::sign_in(&app, "taylor@example.com", "current-password").await;
    second.assert_redirect();

    app.get("/")
        .with_cookies_from(&first)
        .await
        .assert_authenticated_as(&user);
    app.get("/")
        .with_cookies_from(&second)
        .await
        .assert_authenticated_as(&user);

    let changed = common::change_password(
        &app,
        &first,
        "current-password",
        "new-password-1",
        "new-password-1",
    )
    .await;

    changed.assert_redirect();

    // The session that submitted the change stays signed in.
    app.get("/")
        .with_cookies_from(&changed)
        .await
        .assert_authenticated_as(&user);

    // The other session is a guest on its next request.
    app.get("/")
        .with_cookies_from(&second)
        .await
        .assert_guest();

    // The old password no longer signs in; the new one does.
    let old_refused = common::sign_in(&app, "taylor@example.com", "current-password").await;
    app.get("/")
        .with_cookies_from(&old_refused)
        .await
        .assert_guest();

    let new_accepted = common::sign_in(&app, "taylor@example.com", "new-password-1").await;
    new_accepted.assert_redirect();
    app.get("/")
        .with_cookies_from(&new_accepted)
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

/// S2 boundary: the password change lives behind sign-in — a guest posting it
/// is redirected away and the stored credential is unchanged.
#[laravel::test]
async fn a_guest_cannot_change_any_password(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "current-password",
    })
    .await?;

    let refused = app
        .post("/settings/password")
        .form([
            ("current_password", "current-password"),
            ("password", "new-password-1"),
            ("password_confirmation", "new-password-1"),
        ])
        .await;

    refused.assert_redirect();
    app.get("/")
        .with_cookies_from(&refused)
        .await
        .assert_guest();

    // Nothing changed: the old password still signs in.
    let old_still_works = common::sign_in(&app, "taylor@example.com", "current-password").await;
    old_still_works.assert_redirect();
    app.get("/")
        .with_cookies_from(&old_still_works)
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
