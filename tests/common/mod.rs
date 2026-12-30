use base64::Engine;
use laravel::model::create;
use laravel::process::Process;
use laravel::testing::prelude::*;

use app::models::Repository;
use app::support;

/// Signs a user in through the public login page and returns the response,
/// so a test can chain cookie and assertion calls on it. Each call is a
/// separate session (a separate browser or device).
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn sign_in(app: &laravel::Application, email: &str, password: &str) -> laravel::testing::TestResponse {
    app.post("/login")
        .form([("email", email), ("password", password)])
        .await
}

/// Posts a password change from the settings page, carrying the session of
/// the given login response, and returns the response so a test can chain
/// cookie and assertion calls on it.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn change_password(
    app: &laravel::Application,
    session: &laravel::testing::TestResponse,
    current_password: &str,
    new_password: &str,
    new_password_confirmation: &str,
) -> laravel::testing::TestResponse {
    app.post("/settings/password")
        .with_cookies_from(session)
        .form([
            ("current_password", current_password),
            ("password", new_password),
            ("password_confirmation", new_password_confirmation),
        ])
        .await
}

/// Registers a user through the public registration page and returns the
/// response, so a test can chain cookie and assertion calls on it.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn register_user(
    app: &laravel::Application,
    name: &str,
    email: &str,
    password: &str,
) -> laravel::testing::TestResponse {
    app.post("/register")
        .form([("name", name), ("email", email), ("password", password)])
        .await
}

/// Posts a registration attempt from the register page, so a refusal can
/// redirect back to it, and returns the response for chaining assertions.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn attempt_registration(
    app: &laravel::Application,
    name: &str,
    email: &str,
    password: &str,
) -> laravel::testing::TestResponse {
    app.post("/register")
        .form([("name", name), ("email", email), ("password", password)])
        .from("/register")
        .await
}

/// Sets the instance registration policy (mode and allowed email domains) in
/// the settings row. The admin endpoint that edits this row lands with the
/// admin page, so until then the row is fixture state like a seeded account;
/// every stimulus and result still goes through the public registration port.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn set_registration_policy(mode: &str, allowed_domains: &[&str]) -> laravel::Result<()> {
    let domains = allowed_domains
        .iter()
        .map(|domain| (*domain).to_owned())
        .collect::<Vec<_>>();
    let domains_json = serde_json::to_string(&domains).map_err(|error| laravel::Error::msg(error.to_string()))?;

    laravel::db::default_connection()?
        .query("UPDATE instance_settings SET registration_mode = $1, allowed_domains = $2::json, updated_at = NOW()")
        .bind(mode)
        .bind(domains_json)
        .statement()
        .await?;

    Ok(())
}

/// Creates an instance-admin account as fixture state, like a seeded
/// account; every stimulus and result still goes through the public ports.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn create_admin(email: &str) -> laravel::Result<app::models::User> {
    let mut user = create!(app::models::User {
        name: "Admin".to_owned(),
        email: email.to_owned(),
        password: "password",
    })
    .await?;

    laravel::model::update!(user { is_admin: true }).await?;

    Ok(user)
}

/// Creates an invite through the public admin port — an optional email the
/// invite is bound to and an expiry in hours — and returns the response, so
/// a test can read the one-shot link flash and chain assertions on it.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn create_invite(
    app: &laravel::Application,
    admin: &app::models::User,
    email: Option<&str>,
    expires_in_hours: u64,
) -> laravel::testing::TestResponse {
    let mut fields = vec![("expires_in_hours".to_owned(), expires_in_hours.to_string())];

    if let Some(email) = email {
        fields.push(("email".to_owned(), email.to_owned()));
    }

    app.post("/admin/invites").acting_as(admin).form(fields).await
}

/// Reads the one-shot invite link flashed by an invite-create response and
/// returns the invite token it carries, the part after `invite=`.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub fn invite_token_from(create_response: &laravel::testing::TestResponse) -> String {
    let mut link = String::new();

    create_response.assert_session_where("invite_link", |value: String| {
        link = value.clone();
        value.starts_with("/register?invite=kiln_invite_")
    });

    link.trim_start_matches("/register?invite=").to_owned()
}

/// Posts a registration attempt through the public register port carrying an
/// invite token, from the register page that carries the same token, and
/// returns the response for chaining assertions.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn attempt_registration_with_invite(
    app: &laravel::Application,
    invite: &str,
    name: &str,
    email: &str,
    password: &str,
) -> laravel::testing::TestResponse {
    let page = format!("/register?invite={invite}");

    app.post(&page)
        .form([("name", name), ("email", email), ("password", password)])
        .from(&page)
        .await
}

/// Revokes an invite through the public admin port and returns the response.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn revoke_invite(
    app: &laravel::Application,
    admin: &app::models::User,
    invite_id: u64,
) -> laravel::testing::TestResponse {
    app.post(format!("/admin/invites/{invite_id}/revoke"))
        .acting_as(admin)
        .await
}

/// The id of the most recently created invite row.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn latest_invite_id() -> laravel::Result<u64> {
    let id = laravel::db::default_connection()?
        .query("SELECT id FROM invites ORDER BY id DESC LIMIT 1")
        .scalar::<i64>()
        .await?;

    Ok(id.unwrap_or(0) as u64)
}

/// One invite row's consumption: the account that used it, and whether it is
/// used at all.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn invite_consumption(invite_id: u64) -> laravel::Result<(Option<u64>, bool)> {
    let db = laravel::db::default_connection()?;

    let used_by = db
        .query("SELECT used_by FROM invites WHERE id = $1")
        .bind(invite_id as i64)
        .scalar::<Option<i64>>()
        .await?
        .flatten()
        .map(|id| id as u64);

    let used = db
        .query("SELECT used_at IS NOT NULL FROM invites WHERE id = $1")
        .bind(invite_id as i64)
        .scalar::<bool>()
        .await?
        .unwrap_or(false);

    Ok((used_by, used))
}

/// Whether an invite row is revoked.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn invite_is_revoked(invite_id: u64) -> laravel::Result<bool> {
    Ok(laravel::db::default_connection()?
        .query("SELECT revoked_at IS NOT NULL FROM invites WHERE id = $1")
        .bind(invite_id as i64)
        .scalar::<bool>()
        .await?
        .unwrap_or(false))
}

/// Connects an LLM provider through the public settings port, carrying the
/// given session, and returns the response so a test can chain assertions on
/// it. Any omitted field is left out of the form, so the stored value stays.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn connect_llm_provider(
    app: &laravel::Application,
    session: &laravel::testing::TestResponse,
    provider: &str,
    base_url: Option<&str>,
    api_key: Option<&str>,
    model: Option<&str>,
) -> laravel::testing::TestResponse {
    let mut fields = vec![("provider".to_owned(), provider.to_owned())];

    if let Some(base_url) = base_url {
        fields.push(("base_url".to_owned(), base_url.to_owned()));
    }

    if let Some(api_key) = api_key {
        fields.push(("api_key".to_owned(), api_key.to_owned()));
    }

    if let Some(model) = model {
        fields.push(("model".to_owned(), model.to_owned()));
    }

    app.post("/settings/llm").with_cookies_from(session).form(fields).await
}

/// Mints a git access token through the public settings port, carrying the
/// given session; the plain token is flashed once on the response.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn mint_git_token(
    app: &laravel::Application,
    session: &laravel::testing::TestResponse,
) -> laravel::testing::TestResponse {
    app.post("/settings/tokens").with_cookies_from(session).await
}

/// Builds the HTTP basic authorization header a git client sends with a kiln
/// access token (the token rides the password field).
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub fn basic_header(token: &str) -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("taylor:{token}"))
    )
}

/// Issues a git access token for a user as fixture state — like a seeded
/// account — and returns the plain token plus its stored hash. Every
/// stimulus and result still goes through the public git/API ports.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn issue_git_token_for(user: &app::models::User) -> laravel::Result<(String, String)> {
    let (token, hash) = support::issue_git_token()?;

    let mut user = user.clone();

    laravel::model::update!(user { git_token_hash: &hash }).await?;

    Ok((token, hash))
}

/// Posts one admin user action through the public admin port. Every admin
/// action route lives under `/admin/users/{user}/...` inside the
/// authenticated web group and is answered from the admin page.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
async fn admin_user_action(
    app: &laravel::Application,
    admin: &app::models::User,
    user_id: u64,
    action: &str,
) -> laravel::testing::TestResponse {
    app.post(format!("/admin/users/{user_id}/{action}"))
        .acting_as(admin)
        .from("/admin")
        .await
}

/// Promotes a user to instance admin through the public admin port.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn promote_user(
    app: &laravel::Application,
    admin: &app::models::User,
    user_id: u64,
) -> laravel::testing::TestResponse {
    admin_user_action(app, admin, user_id, "promote").await
}

/// Demotes an instance admin through the public admin port.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn demote_user(
    app: &laravel::Application,
    admin: &app::models::User,
    user_id: u64,
) -> laravel::testing::TestResponse {
    admin_user_action(app, admin, user_id, "demote").await
}

/// Disables a user's account through the public admin port.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn disable_user(
    app: &laravel::Application,
    admin: &app::models::User,
    user_id: u64,
) -> laravel::testing::TestResponse {
    admin_user_action(app, admin, user_id, "disable").await
}

/// Re-enables a disabled account through the public admin port.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn enable_user(
    app: &laravel::Application,
    admin: &app::models::User,
    user_id: u64,
) -> laravel::testing::TestResponse {
    admin_user_action(app, admin, user_id, "enable").await
}

/// Resets a user's password to a fresh temporary password through the public
/// admin port; the temporary password is flashed once on the admin page.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn reset_user_password(
    app: &laravel::Application,
    admin: &app::models::User,
    user_id: u64,
) -> laravel::testing::TestResponse {
    admin_user_action(app, admin, user_id, "reset-password").await
}

/// Revokes a user's git access tokens through the public admin port.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn revoke_user_git_tokens(
    app: &laravel::Application,
    admin: &app::models::User,
    user_id: u64,
) -> laravel::testing::TestResponse {
    admin_user_action(app, admin, user_id, "revoke-tokens").await
}

/// Updates the instance registration settings (mode and allowed email
/// domains) through the public admin settings port.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn update_instance_settings(
    app: &laravel::Application,
    admin: &app::models::User,
    registration_mode: &str,
    allowed_domains: &[&str],
) -> laravel::testing::TestResponse {
    let mut fields = vec![("registration_mode".to_owned(), registration_mode.to_owned())];

    for domain in allowed_domains {
        fields.push(("allowed_domains[]".to_owned(), (*domain).to_owned()));
    }

    app.post("/admin/settings")
        .acting_as(admin)
        .from("/admin")
        .form(fields)
        .await
}

/// Reads the one-shot temporary password flashed by a password-reset
/// response, so a test can assert it is shown once and works at login.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub fn temp_password_from(reset_response: &laravel::testing::TestResponse) -> String {
    let mut temp_password = String::new();

    reset_response.assert_session_where("temp_password", |value: String| {
        temp_password = value.clone();
        !value.is_empty()
    });

    temp_password
}

/// How many instance admins the users table holds.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn admin_count() -> laravel::Result<i64> {
    Ok(laravel::db::default_connection()?
        .query("SELECT COUNT(*) FROM users WHERE is_admin")
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

/// Whether the users table flags one account as instance admin.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn user_is_admin(user_id: u64) -> laravel::Result<bool> {
    Ok(laravel::db::default_connection()?
        .query("SELECT is_admin FROM users WHERE id = $1")
        .bind(user_id as i64)
        .scalar::<bool>()
        .await?
        .unwrap_or(false))
}

/// Whether the users table marks one account as disabled.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn user_is_disabled(user_id: u64) -> laravel::Result<bool> {
    Ok(laravel::db::default_connection()?
        .query("SELECT disabled_at IS NOT NULL FROM users WHERE id = $1")
        .bind(user_id as i64)
        .scalar::<bool>()
        .await?
        .unwrap_or(false))
}

/// The git token hash stored for one account, if any.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn git_token_hash_of(user_id: u64) -> laravel::Result<Option<String>> {
    Ok(laravel::db::default_connection()?
        .query("SELECT git_token_hash FROM users WHERE id = $1")
        .bind(user_id as i64)
        .scalar::<Option<String>>()
        .await?
        .flatten())
}

/// The stored password credential of one account, read only to assert the
/// plain temporary password never sits at rest.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn stored_password_of(user_id: u64) -> laravel::Result<Option<String>> {
    Ok(laravel::db::default_connection()?
        .query("SELECT password FROM users WHERE id = $1")
        .bind(user_id as i64)
        .scalar::<Option<String>>()
        .await?
        .flatten())
}

/// How many session rows one account still has.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn session_count_for(user_id: u64) -> laravel::Result<i64> {
    Ok(laravel::db::default_connection()?
        .query("SELECT COUNT(*) FROM sessions WHERE user_id = $1")
        .bind(user_id as i64)
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

/// Creates a repository row plus its bare git directory with a `main` branch
/// holding one commit. Returns the repository and the commit's SHA.
pub async fn seed_repository(user_name: &str, name: &str) -> laravel::Result<(Repository, String)> {
    let user = create!(app::models::User {
        name: user_name.to_owned(),
        email: format!("{user_name}@example.com"),
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name,
        commands: (laravel::db::Json(vec!["echo building".to_owned(), "echo testing".to_owned()])),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let work = work_dir(repository.id);

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["init", "--initial-branch=main"]).await?;
    tokio::fs::write(format!("{work}/README.md"), "# kiln\n").await?;
    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", "first"]).await?;

    let sha = git_output(&work, ["rev-parse", "HEAD"]).await?;

    git(&work, ["push", &support::repository_dir(repository.id), "--all"]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok((repository, sha))
}

/// Seeds a change request whose branch declares an agent review, with the
/// branch fired and no agent reported yet.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_reviewed_change_request(
    app: &laravel::Application,
) -> laravel::Result<(Repository, app::models::User, app::models::ChangeRequest)> {
    use laravel::model::create;

    let (repository, _sha) = seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Reviewed by the kiln")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[(
            ".kiln/workflows/ci.toml",
            "name = \"CI\"\non = [\"push\", \"change_request\"]\n\n[jobs.test]\nsteps = [\n    { run = \"echo testing\" },\n]\n\n[jobs.review]\nneeds = [\"test\"]\nsteps = [\n    { uses = \"kiln/agent\", with = { prompt = \"review the diff\" } },\n]\n",
        )],
    )
    .await?;

    // The change branch fires; no provider is connected, so the declared
    // review skips with a recorded notice.
    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    Ok((repository, author, change_request))
}

/// Adds a branch with one new commit, and pushes it to the bare repository.
/// The commit rewrites `README.md`, so two seeded branches conflict.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_branch(repository: &Repository, name: &str) -> laravel::Result<()> {
    let work = format!("{}-{}", work_dir(repository.id), name);

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["clone", &support::repository_dir(repository.id), "."]).await?;
    git(&work, ["switch", "-c", name]).await?;
    tokio::fs::write(format!("{work}/README.md"), format!("# {name}\n")).await?;
    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", name]).await?;
    git(&work, ["push", "origin", name]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(())
}

pub fn work_dir(repository_id: u64) -> String {
    laravel::config()
        .app
        .storage_path(format!("app/test-work/{repository_id}"))
        .to_string_lossy()
        .into_owned()
}

#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
async fn git_as(work: &str, name: &str, email: &str, args: &[&str]) -> laravel::Result<()> {
    let name_cfg = format!("user.name={name}");
    let email_cfg = format!("user.email={email}");
    let full = ["git", "-C", work, "-c", &name_cfg, "-c", &email_cfg]
        .into_iter()
        .chain(args.iter().copied());

    Process::new(full).run().await?.ensure_successful()?;

    Ok(())
}

/// Like `git_as`, with fixed author/committer dates so history order is
/// deterministic regardless of when the test runs.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
async fn git_dated(work: &str, name: &str, email: &str, date: &str, args: &[&str]) -> laravel::Result<()> {
    let name_cfg = format!("user.name={name}");
    let email_cfg = format!("user.email={email}");
    let full = ["git", "-C", work, "-c", &name_cfg, "-c", &email_cfg]
        .into_iter()
        .chain(args.iter().copied());

    Process::new(full)
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

/// A repository shaped for browsing tests: several commits by different
/// authors with fixed dates, nested directories, markdown, a binary image, a
/// file with a space and one with non-ASCII in its name, an oversized text
/// file, a branch that renames a file, and a merge commit on the default
/// branch. Returns the repository and its owner.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_code_repository() -> laravel::Result<(Repository, app::models::User)> {
    let user = create!(app::models::User {
        name: "Taylor".to_owned(),
        email: "taylor@example.com".to_owned(),
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "code-demo",
        commands: (laravel::db::Json(vec!["echo hi".to_owned()])),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let work = format!("{}-browse", work_dir(repository.id));

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["init", "--initial-branch=main"]).await?;

    // Root commit: a small tree with one of everything the viewer handles.
    tokio::fs::write(format!("{work}/README.md"), "# code-demo\n\nRead me.\n").await?;
    tokio::fs::create_dir_all(format!("{work}/docs")).await?;
    tokio::fs::write(format!("{work}/docs/guide.md"), "# Guide\n\nSteps.\n").await?;
    tokio::fs::create_dir_all(format!("{work}/src")).await?;
    tokio::fs::write(format!("{work}/src/main.rs"), "fn main() {\n    println!(\"v1\");\n}\n").await?;
    tokio::fs::write(format!("{work}/src/lib.rs"), "pub fn lib() {}\n").await?;
    tokio::fs::create_dir_all(format!("{work}/assets")).await?;
    tokio::fs::write(
        format!("{work}/assets/logo.png"),
        vec![
            0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, b'k', b'i', b'l', b'n',
        ],
    )
    .await?;
    tokio::fs::write(format!("{work}/my file.txt"), "spaces in the name\n").await?;
    tokio::fs::write(format!("{work}/caf\u{e9}.md"), "# Caf\u{e9}\n\nUnicode name.\n").await?;
    tokio::fs::write(format!("{work}/big.txt"), vec![b'x'; 1_500_000]).await?;
    git(&work, ["add", "-A"]).await?;
    git_dated(
        &work,
        "Taylor",
        "taylor@example.com",
        "2026-06-01T10:00:00+00:00",
        &["commit", "-m", "the root commit"],
    )
    .await?;

    // A second commit by a different author.
    tokio::fs::write(format!("{work}/src/main.rs"), "fn main() {\n    println!(\"v2\");\n}\n").await?;
    tokio::fs::write(format!("{work}/NOTES.md"), "notes\n").await?;
    git(&work, ["add", "-A"]).await?;
    git_dated(
        &work,
        "Ada",
        "ada@example.com",
        "2026-06-01T11:00:00+00:00",
        &["commit", "-m", "bump the version"],
    )
    .await?;

    // A branch that renames a file (with a space in its name).
    git(&work, ["checkout", "-b", "feature/rename"]).await?;
    git(&work, ["mv", "my file.txt", "renamed file.txt"]).await?;
    git_dated(
        &work,
        "Ada",
        "ada@example.com",
        "2026-06-01T12:00:00+00:00",
        &["commit", "-m", "rename the file"],
    )
    .await?;

    // A merge commit on the default branch.
    git(&work, ["checkout", "main"]).await?;
    git(&work, ["checkout", "-b", "side"]).await?;
    tokio::fs::write(format!("{work}/SIDE.md"), "side work\n").await?;
    git(&work, ["add", "-A"]).await?;
    git_dated(
        &work,
        "Ada",
        "ada@example.com",
        "2026-06-01T13:00:00+00:00",
        &["commit", "-m", "side work"],
    )
    .await?;
    git(&work, ["checkout", "main"]).await?;
    git_dated(
        &work,
        "Taylor",
        "taylor@example.com",
        "2026-06-01T14:00:00+00:00",
        &["merge", "--no-ff", "side", "-m", "merge side"],
    )
    .await?;

    git(&work, ["push", &support::repository_dir(repository.id), "--all"]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok((repository, user))
}

async fn git<'a>(work: &'a str, args: impl IntoIterator<Item = &'a str>) -> laravel::Result<()> {
    let full = ["git", "-C", work].into_iter().chain(args);

    Process::new(full).run().await?.ensure_successful()?;

    Ok(())
}

async fn git_configured<'a>(work: &'a str, args: impl IntoIterator<Item = &'a str>) -> laravel::Result<()> {
    let identity = ["user.email=taylor@example.com", "user.name=Taylor"];

    let full = ["git", "-C", work, "-c", identity[0], "-c", identity[1]]
        .into_iter()
        .chain(args);

    Process::new(full).run().await?.ensure_successful()?;

    Ok(())
}

async fn git_output<'a>(work: &'a str, args: impl IntoIterator<Item = &'a str>) -> laravel::Result<String> {
    let full = ["git", "-C", work].into_iter().chain(args);

    let result = Process::new(full).run().await?.ensure_successful()?;

    Ok(result.output().trim().to_owned())
}

/// Reads one file from a branch of the bare repository, or `None` when the
/// branch does not hold it.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn file_on_branch(repository_id: u64, branch: &str, path: &str) -> laravel::Result<Option<String>> {
    let result = Process::new(["git", "show", &format!("{branch}:{path}")])
        .path(support::repository_dir(repository_id))
        .run()
        .await?;

    if result.successful() {
        Ok(Some(result.output().into_owned()))
    } else {
        Ok(None)
    }
}

/// Creates a local bare git repository fixture on disk with the real git
/// binary (no process fake), holding one commit whose README carries
/// `marker`, and returns the bare repo's path and that commit's SHA. The
/// real-git import test clones from this fixture over a file:// URL.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_local_bare_repo(name: &str, marker: &str) -> laravel::Result<(String, String)> {
    let base = laravel::config()
        .app
        .storage_path(format!("app/test-work/{name}"))
        .to_string_lossy()
        .into_owned();
    let work = format!("{base}-work");
    let bare = format!("{base}.git");

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::remove_dir_all(&bare).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["init", "--initial-branch=main"]).await?;
    tokio::fs::write(format!("{work}/README.md"), format!("# {marker}\n")).await?;
    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", "fixture commit"]).await?;
    let sha = git_output(&work, ["rev-parse", "HEAD"]).await?;
    git(&work, ["clone", "--bare", &work, &bare]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok((bare, sha))
}

/// The import staging directories currently on disk, so a test can prove a
/// failed import left no temporary clone behind.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn import_dirs() -> laravel::Result<Vec<String>> {
    let parent = laravel::config()
        .app
        .storage_path("imports")
        .to_string_lossy()
        .into_owned();

    let mut dirs = Vec::new();

    if let Ok(mut entries) = tokio::fs::read_dir(&parent).await {
        while let Some(entry) = entries.next_entry().await? {
            dirs.push(entry.file_name().to_string_lossy().into_owned());
        }
    }

    dirs.sort();

    Ok(dirs)
}

/// The bare repository directories currently on disk, so a test can prove a
/// failed create or import left no directory behind.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn repository_dirs() -> laravel::Result<Vec<String>> {
    let parent = laravel::config()
        .app
        .storage_path("repos")
        .to_string_lossy()
        .into_owned();

    let mut dirs = Vec::new();

    if let Ok(mut entries) = tokio::fs::read_dir(&parent).await {
        while let Some(entry) = entries.next_entry().await? {
            dirs.push(entry.file_name().to_string_lossy().into_owned());
        }
    }

    dirs.sort();

    Ok(dirs)
}

/// Creates a fresh user for a one-click sample scenario.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn fresh_user(name: &str) -> laravel::Result<app::models::User> {
    create!(app::models::User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await
}

/// Clicks "Try a sample repository" as `user`, through the public route.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn try_sample_repository(
    app: &laravel::Application,
    user: &app::models::User,
) -> laravel::testing::TestResponse {
    app.post("/sample-repository").acting_as(user).await
}

/// The repositories owned by `user_id`, oldest first.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn repositories_of(user_id: u64) -> laravel::Result<Vec<Repository>> {
    Repository::query()
        .filter(Repository::user_id.eq(user_id))
        .order_by(Repository::id.asc())
        .get()
        .await
}

/// The runs of a repository, oldest first.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn builds_of(repository_id: u64) -> laravel::Result<Vec<app::models::Build>> {
    app::models::Build::query()
        .filter(app::models::Build::repository_id.eq(repository_id))
        .order_by(app::models::Build::id.asc())
        .get()
        .await
}

/// The file paths at the repository's default-branch head, sorted, as the
/// seeded tree comparison reads them.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn head_tree_paths(repository_id: u64) -> laravel::Result<Vec<String>> {
    let branch = support::default_branch(repository_id).await?;

    let mut paths: Vec<String> = support::files_at_ref(repository_id, &branch)
        .await?
        .into_iter()
        .map(|file| file.path)
        .collect();

    paths.sort();

    Ok(paths)
}

/// Adds a branch with the given files committed on top of the trunk, and
/// pushes it to the bare repository.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_branch_with_files(
    repository: &Repository,
    name: &str,
    files: &[(&str, &str)],
) -> laravel::Result<()> {
    let work = format!("{}-{}", work_dir(repository.id), name);

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["clone", &support::repository_dir(repository.id), "."]).await?;

    if git(&work, ["checkout", name]).await.is_err() {
        git(&work, ["checkout", "-b", name]).await?;
    }

    for (path, contents) in files {
        let full = format!("{work}/{path}");
        tokio::fs::create_dir_all(std::path::Path::new(&full).parent().unwrap()).await?;
        tokio::fs::write(full, contents).await?;
    }

    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", name]).await?;
    git(&work, ["push", "origin", name]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(())
}

/// Stores (or replaces) a git source credential for `host` from the settings
/// page, as the signed-in `user`, and returns the response for chaining.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn store_git_source_credential(
    app: &laravel::Application,
    user: &app::models::User,
    host: &str,
    token: &str,
) -> laravel::testing::TestResponse {
    app.post("/settings/git-source-credentials")
        .acting_as(user)
        .form([("host", host), ("token", token)])
        .await
}

/// Deletes the git source credential for `host` from the settings page, as the
/// signed-in `user`, and returns the response for chaining.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn delete_git_source_credential(
    app: &laravel::Application,
    user: &app::models::User,
    host: &str,
) -> laravel::testing::TestResponse {
    app.post("/settings/git-source-credentials/delete")
        .acting_as(user)
        .form([("host", host)])
        .await
}

/// Creates a local bare git repository fixture on disk with the real git
/// binary (no process fake), holding one commit with the given files, and
/// returns the bare repo's path and that commit's SHA. The real-git skill and
/// plugin install tests clone from this fixture over a file:// URL.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_local_bare_repo_with_files(name: &str, files: &[(&str, &str)]) -> laravel::Result<(String, String)> {
    let base = laravel::config()
        .app
        .storage_path(format!("app/test-work/{name}"))
        .to_string_lossy()
        .into_owned();
    let work = format!("{base}-work");
    let bare = format!("{base}.git");

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::remove_dir_all(&bare).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["init", "--initial-branch=main"]).await?;

    for (path, contents) in files {
        let full = format!("{work}/{path}");
        tokio::fs::create_dir_all(std::path::Path::new(&full).parent().unwrap()).await?;
        tokio::fs::write(full, contents).await?;
    }

    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", "fixture commit"]).await?;
    let sha = git_output(&work, ["rev-parse", "HEAD"]).await?;
    git(&work, ["clone", "--bare", &work, &bare]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok((bare, sha))
}

/// The configured base directory installed agent skills live under.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub fn agent_skills_base() -> String {
    laravel::config()
        .app
        .storage_path("agent-skills")
        .to_string_lossy()
        .into_owned()
}

/// The configured base directory installed agent plugins live under.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub fn agent_plugins_base() -> String {
    laravel::config()
        .app
        .storage_path("agent-plugins")
        .to_string_lossy()
        .into_owned()
}

/// The install directory names currently under one user's agent-skills base,
/// so a test can prove a refused or failed install left nothing behind.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn agent_skill_dirs(user_id: u64) -> laravel::Result<Vec<String>> {
    install_dir_entries("agent-skills", user_id).await
}

/// The install directory names currently under one user's agent-plugins base.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn agent_plugin_dirs(user_id: u64) -> laravel::Result<Vec<String>> {
    install_dir_entries("agent-plugins", user_id).await
}

/// The top-level entries of one install base, so a test can prove an escaping
/// rename left nothing outside the per-user directory.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn agent_install_root_entries(base: &str) -> laravel::Result<Vec<String>> {
    let parent = laravel::config().app.storage_path(base).to_string_lossy().into_owned();

    let mut entries = Vec::new();

    if let Ok(mut read_dir) = tokio::fs::read_dir(&parent).await {
        while let Some(entry) = read_dir.next_entry().await? {
            entries.push(entry.file_name().to_string_lossy().into_owned());
        }
    }

    entries.sort();

    Ok(entries)
}

/// The sorted entry names directly under `{kind}/{user_id}` in storage.
async fn install_dir_entries(kind: &str, user_id: u64) -> laravel::Result<Vec<String>> {
    let parent = laravel::config()
        .app
        .storage_path(format!("{kind}/{user_id}"))
        .to_string_lossy()
        .into_owned();

    let mut entries = Vec::new();

    if let Ok(mut read_dir) = tokio::fs::read_dir(&parent).await {
        while let Some(entry) = read_dir.next_entry().await? {
            entries.push(entry.file_name().to_string_lossy().into_owned());
        }
    }

    entries.sort();

    Ok(entries)
}
