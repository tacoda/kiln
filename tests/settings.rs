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
//!
//! Extended for the S6 observation (promise P6): the settings page hands the
//! signed-in user the stored provider, base URL and model values together
//! with the git token state, and the stored API key value never appears on
//! the page — only the flag that a key is stored. Stimuli enter only through
//! the declared boundaries: POST /login (public sign-in), POST /settings/llm
//! and POST /settings/tokens (the public settings ports that store the
//! fixture values and mint the token), and GET /settings — the driving port
//! (F244) whose Inertia page props are the observation channel (F231,
//! settings-page-props agreement, producer src/http/handlers/settings.rs:9).
//! Payload positions used, citing the S6 DESIGN records: O1 the provider /
//! base_url / api_key / model form fields of POST /settings/llm; O2 the
//! git-token mint of POST /settings/tokens with its one-shot flashed token;
//! O3 the GET /settings page props llm_provider / llm_base_url / llm_model /
//! llm_api_key_set / has_git_token; O4 the api_key plaintext that must never
//! appear anywhere in the GET /settings body; O5 the email / password fields
//! of POST /login.

mod common;

use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

use app::models::{Membership, Repository, Role, User};

const RECEIVE_PATH: &str = "git-receive-pack";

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

    let (token, _) = common::issue_git_token_for(&user).await?;

    let _processes = process::fake().with(
        "git http-backend",
        process::result().output("Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nok"),
    );

    app.post(format!("/git/{}/{}", repository.id, RECEIVE_PATH))
        .header("authorization", common::basic_header(&token))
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

    let (token, _) = common::issue_git_token_for(&reader).await?;

    app.post(format!("/git/{}/{}", repository.id, RECEIVE_PATH))
        .header("authorization", common::basic_header(&token))
        .header("content-type", "application/x-git-receive-pack-request")
        .body("")
        .await
        .assert_forbidden();

    Ok(())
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
    app.get("/").with_cookies_from(&new_does_not_work).await.assert_guest();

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

    let refused = common::change_password(&app, &session, "current-password", "new-password-1", "new-password-2").await;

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

    let changed = common::change_password(&app, &first, "current-password", "new-password-1", "new-password-1").await;

    changed.assert_redirect();

    // The session that submitted the change stays signed in.
    app.get("/")
        .with_cookies_from(&changed)
        .await
        .assert_authenticated_as(&user);

    // The other session is a guest on its next request.
    app.get("/").with_cookies_from(&second).await.assert_guest();

    // The old password no longer signs in; the new one does.
    let old_refused = common::sign_in(&app, "taylor@example.com", "current-password").await;
    app.get("/").with_cookies_from(&old_refused).await.assert_guest();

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
    app.get("/").with_cookies_from(&refused).await.assert_guest();

    // Nothing changed: the old password still signs in.
    let old_still_works = common::sign_in(&app, "taylor@example.com", "current-password").await;
    old_still_works.assert_redirect();
    app.get("/")
        .with_cookies_from(&old_still_works)
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

/// S6 oracle (P6, O3): after storing an agent provider connection and
/// minting a git token through the public settings ports, the settings page
/// carries the stored provider, base URL and model values plus the git token
/// state for the signed-in user.
#[laravel::test]
async fn the_settings_page_shows_the_stored_provider_base_url_and_model(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let session = common::sign_in(&app, "taylor@example.com", "password").await;
    session.assert_redirect();

    let connected = common::connect_llm_provider(
        &app,
        &session,
        "anthropic",
        Some("https://gateway.example.test"),
        Some("sk-ant-secret-9f8e7d6c5b4a"),
        Some("claude-sonnet-4-5"),
    )
    .await;
    connected.assert_redirect();

    let minted = common::mint_git_token(&app, &session).await;
    minted.assert_redirect();

    let page = app.get("/settings").with_cookies_from(&minted).await;

    page.assert_ok();
    page.assert_inertia()
        .component("Settings")
        .equals("name", "Taylor")
        .equals("email", "taylor@example.com")
        .equals("llm_provider", "anthropic")
        .equals("llm_base_url", "https://gateway.example.test")
        .equals("llm_model", "claude-sonnet-4-5")
        .equals("llm_api_key_set", true)
        .equals("has_git_token", true);

    Ok(())
}

/// S6 oracle (P6, O4): the stored API key value never reaches the settings
/// page — neither as a page prop nor inside the shared signed-in user — only
/// the flag that a key is stored.
#[laravel::test]
async fn the_settings_page_never_exposes_the_stored_api_key(app: Application) -> laravel::Result<()> {
    let api_key = "sk-ant-secret-9f8e7d6c5b4a";

    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let session = common::sign_in(&app, "taylor@example.com", "password").await;
    session.assert_redirect();

    let connected = common::connect_llm_provider(&app, &session, "anthropic", None, Some(api_key), None).await;
    connected.assert_redirect();

    let page = app.get("/settings").with_cookies_from(&session).await;

    page.assert_ok().assert_dont_see(api_key);
    page.assert_inertia()
        .component("Settings")
        .missing("llm_api_key")
        .missing("auth.user.llm_api_key")
        .equals("llm_api_key_set", true);

    Ok(())
}

#[laravel::test]
async fn test_connection_reports_success_inline_and_stores_nothing(app: Application) -> laravel::Result<()> {
    let api_key = "sk-ant-secret-9f8e7d6c5b4a";

    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let session = common::sign_in(&app, "taylor@example.com", "password").await;
    session.assert_redirect();

    let connected = common::connect_llm_provider(
        &app,
        &session,
        "anthropic",
        Some("https://gateway.example.test"),
        Some(api_key),
        Some("claude-sonnet-4-5"),
    )
    .await;
    connected.assert_redirect();

    // The test connection makes one small safe request to the base URL.
    let http = laravel::http::client::fake().with(
        "gateway.example.test/*",
        laravel::http::client::sequence().push(serde_json::json!({
            "content": [{ "type": "text", "text": "ok" }],
            "stop_reason": "end_turn",
            "usage": { "input_tokens": 1, "output_tokens": 1 },
        })),
    );

    let tested = app.post("/settings/llm/test").with_cookies_from(&session).await;
    tested.assert_redirect();

    http.assert_sent(|request| {
        request.url().contains("gateway.example.test/v1/messages")
            && request.has_header("x-api-key", api_key)
            && request.data()["max_tokens"] == 1
            && request.data()["model"] == "claude-sonnet-4-5"
    });

    // The outcome is flashed to the settings page inline; nothing new is stored.
    let page = app.get("/settings").with_cookies_from(&tested).await;

    page.assert_ok().assert_dont_see(api_key);
    page.assert_inertia()
        .component("Settings")
        .equals("llm_test_ok", true)
        .equals("llm_test_error", "")
        .equals("llm_api_key_set", true)
        .missing("llm_api_key");

    let stored = User::find_or_fail(user.id).await?;
    assert_eq!(
        stored.llm_api_key.as_ref().map(|key| key.to_string()),
        Some(api_key.to_owned())
    );

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn test_connection_reports_failure_inline_without_leaking_the_key(app: Application) -> laravel::Result<()> {
    let api_key = "sk-ant-secret-9f8e7d6c5b4a";

    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let session = common::sign_in(&app, "taylor@example.com", "password").await;
    session.assert_redirect();

    let connected = common::connect_llm_provider(
        &app,
        &session,
        "anthropic",
        Some("https://gateway.example.test"),
        Some(api_key),
        None,
    )
    .await;
    connected.assert_redirect();

    let http = laravel::http::client::fake().with("gateway.example.test/*", 401);

    let tested = app.post("/settings/llm/test").with_cookies_from(&session).await;
    tested.assert_redirect();

    let page = app.get("/settings").with_cookies_from(&tested).await;

    page.assert_ok().assert_dont_see(api_key);
    page.assert_inertia()
        .component("Settings")
        .equals("llm_test_ok", false)
        .equals("llm_test_error", "the provider answered HTTP 401 Unauthorized")
        .missing("llm_api_key")
        .missing("auth.user.llm_api_key");

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn mcp_server_auth_is_stored_encrypted_shown_as_set_and_never_serialized(
    app: Application,
) -> laravel::Result<()> {
    use app::support::AgentConfig;

    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/settings/agents")
        .acting_as(&user)
        .form([
            ("mcp_servers", "docs https://mcp.example.com/mcp\n"),
            (
                "mcp_auth",
                "docs bearer sk-mcp-bearer-token\ndocs header X-Api-Key abc-123-secret\n",
            ),
        ])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = AgentConfig::for_user(user.agent_config.as_ref());

    let server = &config.mcp_servers[0];
    let auth = server.auth.as_ref().expect("auth is stored");

    // At rest the values are ciphertext; decrypted they match what was entered.
    let stored = serde_json::to_string(&config)?;
    assert!(
        !stored.contains("sk-mcp-bearer-token"),
        "plaintext in the stored config: {stored}"
    );
    assert!(
        !stored.contains("abc-123-secret"),
        "plaintext in the stored config: {stored}"
    );

    assert_eq!(auth.bearer_token().unwrap().as_deref(), Some("sk-mcp-bearer-token"));
    assert_eq!(
        auth.headers().unwrap(),
        vec![("X-Api-Key".to_owned(), "abc-123-secret".to_owned())]
    );

    // The page reports which servers have auth without any value, and the
    // shared signed-in user no longer carries the agent config at all.
    let page = app.get("/settings").acting_as(&user).await;

    page.assert_ok()
        .assert_dont_see("sk-mcp-bearer-token")
        .assert_dont_see("abc-123-secret");
    page.assert_inertia()
        .component("Settings")
        .equals("mcp_servers_with_auth", serde_json::json!(["docs"]))
        .missing("auth.user.agent_config");

    // Replacing the bearer token keeps the header; `clear` removes all auth.
    app.post("/settings/agents")
        .acting_as(&user)
        .form([
            ("mcp_servers", "docs https://mcp.example.com/mcp\n"),
            ("mcp_auth", "docs bearer sk-mcp-new-token\n"),
        ])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = AgentConfig::for_user(user.agent_config.as_ref());
    let auth = config.mcp_servers[0].auth.as_ref().expect("auth kept");

    assert_eq!(auth.bearer_token().unwrap().as_deref(), Some("sk-mcp-new-token"));
    assert_eq!(
        auth.headers().unwrap(),
        vec![("X-Api-Key".to_owned(), "abc-123-secret".to_owned())],
        "servers that stay listed keep their stored auth"
    );

    app.post("/settings/agents")
        .acting_as(&user)
        .form([
            ("mcp_servers", "docs https://mcp.example.com/mcp\n"),
            ("mcp_auth", "docs clear\n"),
        ])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = AgentConfig::for_user(user.agent_config.as_ref());
    assert!(config.mcp_servers[0].auth.is_none());

    // An auth line naming an unknown server is rejected.
    app.post("/settings/agents")
        .acting_as(&user)
        .form([
            ("mcp_servers", "docs https://mcp.example.com/mcp\n"),
            ("mcp_auth", "ghost bearer nope\n"),
        ])
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn plain_name_url_mcp_config_keeps_working_without_auth(app: Application) -> laravel::Result<()> {
    use app::support::AgentConfig;

    // The old stored shape (no auth field) still deserializes.
    let old = r#"{"tools":["list_files"],"mcp_servers":[{"name":"docs","url":"https://mcp.example.com/mcp","enabled":true}]}"#;
    let config: AgentConfig = serde_json::from_str(old)?;
    assert!(config.mcp_servers[0].auth.is_none());

    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/settings/agents")
        .acting_as(&user)
        .form([("mcp_servers", "docs https://mcp.example.com/mcp\n")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.mcp_servers.len(), 1);
    assert_eq!(config.mcp_servers[0].url, "https://mcp.example.com/mcp");
    assert!(config.mcp_servers[0].auth.is_none());
    assert!(config.mcp_servers_with_auth().is_empty());

    Ok(())
}

/// S3 oracle (real local git remote, promises P1/P3): a skill installed
/// from a real local git remote — a bare repository seeded on disk and
/// cloned by the real git binary over file:// with no process fake — lands
/// as a real directory under the configured agent-skills base with the
/// remote's own SKILL.md, and agent_config records the credential-free
/// source.
#[laravel::test]
async fn a_skill_installed_from_a_real_local_git_remote_lands_under_the_skills_base(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let (remote, _sha) = common::seed_local_bare_repo_with_files(
        "s3-skill-remote",
        &[("SKILL.md", "# Remote skill\nReal clone marker.\n")],
    )
    .await?;

    // No process fake: the real git binary performs the clone.
    app.post("/settings/agent-skills")
        .acting_as(&user)
        .form([("name", "remote-skill"), ("source", &format!("file://{remote}"))])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = app::support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.skills.len(), 1);
    assert_eq!(config.skills[0].name, "remote-skill");
    assert_eq!(config.skills[0].source, format!("file://{remote}"));

    let dir = config.skills[0].dir(user.id);
    let base = std::fs::canonicalize(common::agent_skills_base()).expect("the skills base");
    let canonical = std::fs::canonicalize(&dir).expect("the installed skill dir");

    assert!(
        canonical.starts_with(&base),
        "the installed dir {canonical:?} escapes the base {base:?}"
    );
    assert!(
        !std::fs::symlink_metadata(&dir)
            .map(|metadata| metadata.file_type().is_symlink())
            .unwrap_or(false),
        "the installed dir must not be a symlink"
    );

    let instructions = config.skills[0].instructions(user.id).await?;
    assert!(
        instructions.contains("Real clone marker"),
        "the installed SKILL.md is the remote's own: {instructions}"
    );

    Ok(())
}

/// S3 oracle (real local git remote, promises P1/P3): a plugin installed
/// from a real local git remote over file:// lands under the configured
/// agent-plugins base under its manifest name, with the manifest and
/// instructions readable there.
#[laravel::test]
async fn a_plugin_installed_from_a_real_local_git_remote_lands_under_the_plugins_base(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let (remote, _sha) = common::seed_local_bare_repo_with_files(
        "s3-plugin-remote",
        &[
            (
                "kiln.agent-plugin.json",
                r#"{"name": "remote-plugin", "version": "2.1.0", "instructions": "INSTRUCTIONS.md"}"#,
            ),
            ("INSTRUCTIONS.md", "Ship on Tuesdays.\n"),
        ],
    )
    .await?;

    // No process fake: the real git binary performs the clone.
    app.post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", &format!("file://{remote}"))])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let config = app::support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.plugins.len(), 1);
    assert_eq!(config.plugins[0].name, "remote-plugin");
    assert_eq!(config.plugins[0].version, "2.1.0");
    assert_eq!(config.plugins[0].source, format!("file://{remote}"));

    let dir = config.plugins[0].dir(user.id);
    let base = std::fs::canonicalize(common::agent_plugins_base()).expect("the plugins base");
    let canonical = std::fs::canonicalize(&dir).expect("the installed plugin dir");

    assert!(
        canonical.starts_with(&base),
        "the installed dir {canonical:?} escapes the base {base:?}"
    );

    let manifest = config.plugins[0].manifest(user.id).await?;
    assert_eq!(manifest.name, "remote-plugin");
    assert_eq!(
        config.plugins[0].instructions(user.id).await?.as_deref(),
        Some("Ship on Tuesdays.\n")
    );

    Ok(())
}

/// S3 oracle (K7, promise P3): a real-git skill install that fails — the
/// file:// remote is not a git repository, and no process fake is active —
/// is refused, names the source, and leaves no directory and no config
/// entry behind.
#[laravel::test]
async fn a_real_git_failure_installing_a_skill_is_refused_and_leaves_no_directory_or_config_entry(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let dirs_before = common::agent_skill_dirs(user.id).await?;

    // No process fake: the real git binary fails on the missing remote.
    let response = app
        .post("/settings/agent-skills")
        .acting_as(&user)
        .form([
            ("name", "doomed-remote"),
            ("source", "file:///nonexistent/kiln-s3-doomed.git"),
        ])
        .await;

    response.assert_status(409);
    response.assert_see("file:///nonexistent/kiln-s3-doomed.git");

    assert_eq!(
        common::agent_skill_dirs(user.id).await?,
        dirs_before,
        "a failed real install left no directory behind"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        app::support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "a failed real install left no config entry"
    );

    Ok(())
}

/// S3 oracle (K7, promise P3): the same real-git failure on the plugin
/// port — refused, naming the source, leaving no plugin directory and no
/// config entry.
#[laravel::test]
async fn a_real_git_failure_installing_a_plugin_is_refused_and_leaves_no_directory_or_config_entry(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let dirs_before = common::agent_plugin_dirs(user.id).await?;

    // No process fake: the real git binary fails on the missing remote.
    let response = app
        .post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", "file:///nonexistent/kiln-s3-doomed-plugin.git")])
        .await;

    response.assert_status(409);
    response.assert_see("file:///nonexistent/kiln-s3-doomed-plugin.git");

    assert_eq!(
        common::agent_plugin_dirs(user.id).await?,
        dirs_before,
        "a failed real install left no directory behind"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        app::support::AgentConfig::for_user(user.agent_config.as_ref())
            .plugins
            .is_empty(),
        "a failed real install left no config entry"
    );

    Ok(())
}
