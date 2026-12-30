//! Public oracle for git source credentials (slice S1, promises P1 and P2):
//! a signed-in user manages per-host git source credentials from the Settings
//! page — add/replace/delete host+token — stored encrypted, with only the
//! normalized hosts listed back on the page (public oracle F196/F197/F198).
//!
//! Stimuli enter only through the declared driving port (F218): POST
//! /settings/git-source-credentials, POST /settings/git-source-credentials/delete
//! and GET /settings, all inside the Authenticate group, plus the public
//! sign-in state of a guest. The driven ports observed are the
//! git_source_credentials table (F219) and the Inertia props of the Settings
//! page (F220). Payload positions used, citing the S1 DESIGN records: O1 the
//! host / token form fields of POST /settings/git-source-credentials; O2 the
//! host form field of POST /settings/git-source-credentials/delete; O3 the
//! git_source_hosts prop of GET /settings; O4 the raw host / token columns of
//! the git_source_credentials table, read as stored bytes; O5 the plaintext
//! token, which must never appear in any response payload or plaintext column
//! (K1, K4).
//!
//! Obligations and their checks: K1/K4 — the raw token column is ciphertext
//! that decrypts back to the entered value (encrypted round-trip, law L3)
//! and no token appears in the page payload; K3/L4 — host matching is exact
//! and case-insensitive after normalization (trim, lowercase, strip one
//! trailing dot; a port stays part of the host key), observed through the
//! stored host column and the listed hosts; host validation refusals — every
//! non-bare-host value and a missing token is refused with an inline field
//! error and stores nothing.
//!
//! Slice S2 drives the same public ports through the import flow: POST
//! /repositories with import_url (O6) and GET /repositories/new (O7). The
//! driven ports observed are the git child process invocation (O8: argv and
//! env captured by process::fake, as in tests/mirrors.rs), the import
//! refusal body (O9: the 409 message), the repositories table row plus the
//! repos/ and imports/ directories on disk (O10), and the journey_events
//! record. Obligations and their checks: L1/T3/T5 with K1/K2/K3 — a stored
//! credential reaches the git child only on an exact https host match, via
//! the per-invocation credential helper and the env-only token pair, never
//! argv; K2 — a URL with embedded user:pass@ is refused at validation
//! before any clone; K7/K8 with L2 (F72-F75) — a failed import leaves no
//! row and no directory, and its refusal carries no token (raw or
//! percent-encoded) and no private/link-local IPv4 literal; T1 with P3 —
//! the import path is exercised for real by the real git binary cloning a
//! local file:// bare repo, no process::fake, and a real-git failure cleans
//! up; T6/D6 — GET /repositories/new passes git_source_hosts (host strings
//! only) for the import hint.
//!
//! Slice S3 drives the skill/plugin install ports: POST /settings/agent-skills
//! (O11 name + O12 source form fields) and POST /settings/agent-plugins (O13
//! source form field). The driven ports observed are the git child process
//! invocation for the install clone (O14: argv and env captured by
//! process::fake, as in tests/mirrors.rs), the install refusal body (O15),
//! the agent-skills/ and agent-plugins/ directories under the configured
//! storage base (O16), and users.agent_config (O17). Obligations and their
//! checks: L1/T5 with K1/K2/K3/K11 — a stored credential reaches the install
//! clone only on an exact https host match, via the per-invocation credential
//! helper and the env-only token pair, never argv; a source URL with embedded
//! user:pass@ is refused before any clone; non-matching hosts and non-https
//! schemes get no credential env and behave as before; K8/L2 — a failed
//! install refusal names the source but carries no token (raw or
//! percent-encoded) and no private/link-local IPv4 literal; K6/K7/L5 — the
//! installed dir is canonicalized under the configured base with no symlink
//! component (dotdot names, symlinked install dirs, symlink escapes in the
//! source, and a manifest rename to an escaping name are all refused with
//! 422 leaving no directory), and a failed install leaves no directory and no
//! agent_config entry; per-user isolation — one user's credential and
//! install dir are never used for another user. The real-git install path
//! (no process::fake, a local bare repo cloned over file://) and its real
//! failure cleanup are extended in tests/settings.rs.
//!
//! Slice S4 drives the same public ports through the hardening contract:
//! POST /repositories with import_url (O6) and POST /settings/agent-skills
//! (O11/O12) and /settings/agent-plugins (O13) with source, observed through
//! the git child argv/env (O8/O14) and the refusal bodies (O9/O15), plus
//! the on-disk log tree. Obligations and their checks: K2 — the scheme
//! allowlist: import and install source URLs outside http(s)/file are
//! refused at validation or with 422 before any network call, embedded
//! user:pass@ is refused, and an scp-style git@ source never reaches git;
//! K2/L1 — a stored credential attaches only to an https URL whose
//! normalized host exactly matches the stored host (case-insensitive, one
//! trailing dot stripped, port kept as part of the key — F63/F90), so
//! http, file://, other-port and other-host clones carry no credential env
//! and no token in argv; K8/L2 — a forced clone failure's refusal names
//! the host but carries no token (raw or percent-encoded), no userinfo, and
//! no private/loopback/link-local IPv4 literal, and no log file holds the
//! token; K1/T6 — page props stay host strings only (covered with S1/S2).

mod common;

use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

use app::models::{Repository, User};
use app::support;

const TOKEN: &str = "kiln_gsc-secret-token-0123456789abcdef";
const OTHER_TOKEN: &str = "kiln_gsc-other-token-fedcba9876543210";

/// S1 public oracle (F196/F197/F198, K1/K4, law L3): the user posts
/// host=GitHub.COM token=<secret>; the row is stored with the normalized host
/// github.com, the page props list github.com and no token value, and the raw
/// database column is ciphertext that decrypts back to the entered token.
#[laravel::test]
async fn storing_a_host_credential_lists_only_the_normalized_host_and_never_the_token(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "GitHub.COM", TOKEN)
        .await
        .assert_redirect();

    // O3: the settings page lists the normalized host only (F197).
    let page = app.get("/settings").acting_as(&user).await;
    page.assert_ok().assert_dont_see(TOKEN);
    page.assert_inertia()
        .component("Settings")
        .equals("git_source_hosts", json!(["github.com"]));

    // O4: the row exists for this user with the normalized host, and the raw
    // token column is ciphertext, not the plaintext (K1/K4); decrypting it with
    // the app key yields the entered token (L3 round-trip).
    app.assert_database_has(
        "git_source_credentials",
        json!({ "user_id": user.id, "host": "github.com" }),
    )
    .await;

    let user_id = user.id as i64;
    let row = laravel::db::query!("SELECT host, token FROM git_source_credentials WHERE user_id = {user_id}")
        .select_one()
        .await?
        .expect("the stored credential row");
    let host: String = row.try_get("host")?;
    let stored: String = row.try_get("token")?;

    assert_eq!(host, "github.com", "the stored host is normalized");
    assert_ne!(
        stored, TOKEN,
        "the raw column must be ciphertext, not the plaintext token"
    );
    assert_eq!(
        laravel::crypt::decrypt_string(&stored)?,
        TOKEN,
        "the ciphertext round-trips to the entered token (L3)"
    );

    Ok(())
}

/// Re-posting the same host (in any case, with surrounding whitespace or one
/// trailing dot) replaces the stored token instead of adding a second row
/// (K3 upsert on the normalized host).
#[laravel::test]
async fn storing_the_same_host_again_replaces_the_token_instead_of_adding_a_row(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();
    common::store_git_source_credential(&app, &user, "  GITHUB.COM.  ", OTHER_TOKEN)
        .await
        .assert_redirect();

    let user_id = user.id as i64;
    let count = laravel::db::query!("SELECT COUNT(*) FROM git_source_credentials WHERE user_id = {user_id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(count, 1, "the same normalized host keeps exactly one row");

    let row = laravel::db::query!("SELECT host, token FROM git_source_credentials WHERE user_id = {user_id}")
        .select_one()
        .await?
        .expect("the stored credential row");
    let host: String = row.try_get("host")?;
    let stored: String = row.try_get("token")?;
    assert_eq!(host, "github.com");
    assert_eq!(
        laravel::crypt::decrypt_string(&stored)?,
        OTHER_TOKEN,
        "the second post replaced the token"
    );

    let page = app.get("/settings").acting_as(&user).await;
    page.assert_ok().assert_dont_see(TOKEN).assert_dont_see(OTHER_TOKEN);
    page.assert_inertia()
        .component("Settings")
        .equals("git_source_hosts", json!(["github.com"]));

    Ok(())
}

/// Deleting a host credential (named in any case) removes the row and the
/// host disappears from the settings page.
#[laravel::test]
async fn deleting_a_host_credential_removes_it_from_the_store_and_the_page(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    common::delete_git_source_credential(&app, &user, "GitHub.COM")
        .await
        .assert_redirect();

    app.assert_database_missing("git_source_credentials", json!({ "user_id": user.id }))
        .await;

    let user_id = user.id as i64;
    let count = laravel::db::query!("SELECT COUNT(*) FROM git_source_credentials WHERE user_id = {user_id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(count, 0, "no credential row remains");

    let page = app.get("/settings").acting_as(&user).await;
    page.assert_ok().assert_dont_see(TOKEN);
    page.assert_inertia()
        .component("Settings")
        .equals("git_source_hosts", json!([]));

    Ok(())
}

/// A host value that is not a bare host — a URL with a scheme, embedded
/// user:pass@ credentials, a path, an empty or whitespace value — is refused
/// with an inline error on the host field and stores nothing (K3: no scheme,
/// userinfo or path is allowed in a stored host).
#[laravel::test]
async fn a_host_that_is_not_a_bare_host_is_refused_with_an_inline_error_and_stores_nothing(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    for host in [
        "https://github.com",
        "user:pw@github.com",
        "github.com/tacoda/kiln",
        "",
        "has spaces",
    ] {
        common::store_git_source_credential(&app, &user, host, TOKEN)
            .await
            .assert_invalid(&["host"]);
    }

    app.assert_database_count("git_source_credentials", 0).await;

    Ok(())
}

/// A credential without a token is refused with an inline error on the token
/// field and stores nothing.
#[laravel::test]
async fn a_credential_without_a_token_is_refused_with_an_inline_error_and_stores_nothing(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/settings/git-source-credentials")
        .acting_as(&user)
        .form([("host", "github.com")])
        .await
        .assert_invalid(&["token"]);

    app.assert_database_count("git_source_credentials", 0).await;

    Ok(())
}

/// Law L4 / constraint K3 through the public port (F88/F89/F90): case
/// variants, surrounding whitespace and one trailing dot all normalize to the
/// same host, while a port stays part of the host key, so github.com:8443 is
/// a distinct stored host from github.com.
#[laravel::test]
async fn host_matching_normalizes_case_and_one_trailing_dot_but_keeps_ports_distinct(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "  GitHub.COM.  ", TOKEN)
        .await
        .assert_redirect();
    // The same normalized host again: still one row.
    common::store_git_source_credential(&app, &user, "github.com.", OTHER_TOKEN)
        .await
        .assert_redirect();
    // A port makes a distinct host key.
    common::store_git_source_credential(&app, &user, "GITHUB.COM:8443", TOKEN)
        .await
        .assert_redirect();

    let user_id = user.id as i64;
    let mut hosts =
        laravel::db::query!("SELECT host FROM git_source_credentials WHERE user_id = {user_id} ORDER BY host")
            .select()
            .await?
            .into_iter()
            .map(|row| row.try_get::<String>("host"))
            .collect::<laravel::Result<Vec<String>>>()?;
    hosts.sort();
    assert_eq!(
        hosts,
        vec!["github.com".to_owned(), "github.com:8443".to_owned()],
        "case and one trailing dot normalize away; the port stays part of the key (L4)"
    );

    let page = app.get("/settings").acting_as(&user).await;
    page.assert_ok().assert_dont_see(TOKEN).assert_dont_see(OTHER_TOKEN);
    page.assert_inertia()
        .component("Settings")
        .contains("git_source_hosts", json!("github.com"))
        .contains("git_source_hosts", json!("github.com:8443"));

    Ok(())
}

/// Credentials are per user: another signed-in user sees an empty host list,
/// never the first user's hosts or token, and cannot delete the first user's
/// credential.
#[laravel::test]
async fn one_users_host_credentials_are_never_listed_for_or_removed_by_another_user(
    app: Application,
) -> laravel::Result<()> {
    let owner = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;
    let other = create!(User {
        name: "Abigail",
        email: "abigail@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &owner, "github.com", TOKEN)
        .await
        .assert_redirect();

    let page = app.get("/settings").acting_as(&other).await;
    page.assert_ok().assert_dont_see(TOKEN);
    page.assert_inertia()
        .component("Settings")
        .equals("git_source_hosts", json!([]));

    // A delete from another user leaves the owner's row untouched.
    common::delete_git_source_credential(&app, &other, "github.com").await;

    app.assert_database_has(
        "git_source_credentials",
        json!({ "user_id": owner.id, "host": "github.com" }),
    )
    .await;

    Ok(())
}

/// A guest is sent to login and can neither store nor delete a credential.
#[laravel::test]
async fn guests_are_sent_to_login_when_managing_host_credentials(app: Application) -> laravel::Result<()> {
    let refused = app
        .post("/settings/git-source-credentials")
        .form([("host", "github.com"), ("token", TOKEN)])
        .await;
    refused.assert_redirect();
    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.post("/settings/git-source-credentials/delete")
        .form([("host", "github.com")])
        .await
        .assert_redirect();

    app.get("/settings").await.assert_redirect();

    app.assert_database_count("git_source_credentials", 0).await;

    Ok(())
}

/// S2 oracle (L1, T3/T5, K1/K2/K3, promises P1/P2): the user stores a
/// credential for a host written in another case with a trailing dot, then
/// imports the private https URL for that host. The git child runs with the
/// per-invocation credential helper on its command line, the token rides
/// only the child's env pair, and no argv element carries the token.
#[laravel::test]
async fn a_matching_https_import_host_gets_the_token_via_credential_helper_and_argv_carries_no_token(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // Stored in another case with surrounding whitespace and one trailing
    // dot: the normalized host still matches the URL's host exactly (K3, L4).
    common::store_git_source_credential(&app, &user, "  GitHub.COM.  ", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone --bare *", "");

    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([
            ("name", "private-import"),
            ("import_url", "https://github.com/tacoda/kiln-private"),
        ])
        .await
        .assert_redirect();

    assert!(
        Repository::first_where(Repository::name.eq("private-import"))
            .await?
            .is_some(),
        "the private import left a repository row"
    );

    // O8: the clone carried the credential helper args and the plain URL,
    // the token reached the child only through its env, and argv is clean (K1).
    processes.assert_ran_where(|clone| {
        clone.command().contains("clone --bare")
            && clone.command().contains("https://github.com/tacoda/kiln-private")
            && clone.command().contains("credential.helper=")
            && clone
                .arguments()
                .iter()
                .all(|arg| !arg.to_string_lossy().contains(TOKEN))
            && !clone.command().contains(TOKEN)
            && clone.env("KILN_GIT_SOURCE_TOKEN") == Some(std::ffi::OsStr::new(TOKEN))
    });

    Ok(())
}

/// S2 oracle (L1, K2, K11): an import URL that is not an exact https match for
/// a stored host — a plain http URL on the stored host, or an https URL on a
/// host the user has no credential for — is cloned with no credential env
/// attached and no token in argv, so public imports behave exactly as
/// before.
#[laravel::test]
async fn an_import_url_without_a_matching_https_credential_gets_no_credential_env(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone --bare *", "");

    for (name, url) in [
        ("plain-http-import", "http://github.com/tacoda/kiln"),
        ("other-host-import", "https://gitlab.com/tacoda/kiln"),
    ] {
        app.post("/repositories")
            .acting_as(&user)
            .from("/repositories/new")
            .form([("name", name), ("import_url", url)])
            .await
            .assert_redirect();
    }

    for url in ["http://github.com/tacoda/kiln", "https://gitlab.com/tacoda/kiln"] {
        processes.assert_ran_where(|clone| {
            clone.command().contains("clone --bare")
                && clone.command().contains(url)
                && clone.env("KILN_GIT_SOURCE_TOKEN").is_none()
                && !clone.command().contains(TOKEN)
                && clone
                    .arguments()
                    .iter()
                    .all(|arg| !arg.to_string_lossy().contains(TOKEN))
        });
    }

    Ok(())
}

/// S2 oracle (K7, K8, L2 with F72-F75, promises P2/P3): the user has a
/// credential for github.com and imports a private URL whose clone fails
/// with git output quoting the token (raw and percent-encoded) and private
/// IPv4 literals. The 409 refusal carries none of them, and no repository
/// row, repository directory or import staging directory remains.
#[laravel::test]
async fn a_failed_private_import_returns_an_error_without_the_token_or_private_ips_and_leaves_nothing_behind(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let encoded_token = TOKEN.replace('-', "%2D");
    let encoded_in_output = encoded_token.clone();
    let repos_before = common::repository_dirs().await?;
    let imports_before = common::import_dirs().await?;

    let _processes = process::fake().with(
        "git *clone --bare *",
        move |_invocation: &process::Invocation| {
            let output = format!(
                "fatal: could not read from the remote\ncredentials rejected: {TOKEN} / {encoded_in_output}\ntried 192.168.1.10 and 10.0.0.5\n"
            );
            process::result().exit_code(128).error_output(output)
        },
    );

    let response = app
        .post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([
            ("name", "doomed-private"),
            ("import_url", "https://github.com/tacoda/kiln-private"),
        ])
        .await;

    response.assert_status(409);
    // O9: the refusal is sanitized — no token (raw or percent-encoded) and
    // no private IPv4 literal survives into the message (K8, L2).
    response.assert_dont_see(TOKEN);
    response.assert_dont_see(&encoded_token);
    response.assert_dont_see("192.168.1.10");
    response.assert_dont_see("10.0.0.5");

    // O10: K7 — no row, no repository directory, no staging directory.
    assert!(
        Repository::first_where(Repository::name.eq("doomed-private"))
            .await?
            .is_none(),
        "a failed import left no repository row"
    );

    let new_repos: Vec<_> = common::repository_dirs()
        .await?
        .into_iter()
        .filter(|dir| !repos_before.contains(dir))
        .collect();
    assert!(
        new_repos.is_empty(),
        "a failed import left no repository directory behind: {new_repos:?}"
    );

    let new_imports: Vec<_> = common::import_dirs()
        .await?
        .into_iter()
        .filter(|dir| !imports_before.contains(dir))
        .collect();
    assert!(
        new_imports.is_empty(),
        "a failed import left no staging directory behind: {new_imports:?}"
    );

    Ok(())
}

/// S2 oracle (T1, promise P3): the import path is exercised for real — no
/// process::fake — by importing a local file:// bare repository with the
/// real git binary. The clone lands in kiln with the fixture's own commit.
#[laravel::test]
async fn importing_a_local_file_repository_runs_the_real_git_import_path(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let (fixture, sha) = common::seed_local_bare_repo("gsc-real-import", "real-import-marker").await?;

    // No process fake: the real git binary performs the clone.
    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([("name", "real-import"), ("import_url", &format!("file://{fixture}"))])
        .await
        .assert_redirect();

    let repository = Repository::first_where(Repository::name.eq("real-import"))
        .await?
        .expect("the real file:// import left a repository row");

    assert!(
        tokio::fs::metadata(support::repository_dir(repository.id))
            .await
            .is_ok(),
        "the import cloned into a repository directory"
    );

    let branch = support::default_branch(repository.id).await?;
    assert_eq!(
        support::head_sha(repository.id, &branch).await?,
        Some(sha),
        "the imported history is the fixture's own commit (a real clone, not a faked one)"
    );

    let readme = common::file_on_branch(repository.id, &branch, "README.md")
        .await?
        .expect("the imported trunk holds the fixture's README");
    assert!(
        readme.contains("real-import-marker"),
        "the README is the fixture's own: {readme}"
    );

    // The history records the import with its actor.
    let events = app::models::JourneyEvent::query()
        .filter(app::models::JourneyEvent::repository_id.eq(repository.id))
        .get()
        .await?;
    assert!(
        events.iter().any(|event| event.kind == "repository.imported"),
        "the import is on the record: {:?}",
        events
            .iter()
            .map(|event| (&event.kind, &event.summary))
            .collect::<Vec<_>>()
    );

    Ok(())
}

/// S2 oracle (T1, K7, promise P3): a real-git import that fails — the file://
/// path is not a git repository, and no process::fake is active — is
/// refused and leaves no row and no directory behind.
#[laravel::test]
async fn a_real_git_import_failure_leaves_no_row_and_no_directory(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repos_before = common::repository_dirs().await?;
    let imports_before = common::import_dirs().await?;

    // No process fake: the real git binary fails on the missing path.
    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([
            ("name", "doomed-real"),
            ("import_url", "file:///nonexistent/kiln-fixture-that-does-not-exist.git"),
        ])
        .await
        .assert_status(409);

    assert!(
        Repository::first_where(Repository::name.eq("doomed-real"))
            .await?
            .is_none(),
        "a failed real import left no repository row"
    );

    let new_repos: Vec<_> = common::repository_dirs()
        .await?
        .into_iter()
        .filter(|dir| !repos_before.contains(dir))
        .collect();
    assert!(
        new_repos.is_empty(),
        "a failed real import left no repository directory behind: {new_repos:?}"
    );

    let new_imports: Vec<_> = common::import_dirs()
        .await?
        .into_iter()
        .filter(|dir| !imports_before.contains(dir))
        .collect();
    assert!(
        new_imports.is_empty(),
        "a failed real import left no staging directory behind: {new_imports:?}"
    );

    Ok(())
}

/// Whether any regular file under `base` contains `needle`.
fn tree_contains(base: &str, needle: &str) -> bool {
    let mut stack = vec![std::path::PathBuf::from(base)];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();

            if entry.file_type().map(|file_type| file_type.is_dir()).unwrap_or(false) {
                stack.push(path);
            } else if let Ok(contents) = std::fs::read_to_string(&path)
                && contents.contains(needle)
            {
                return true;
            }
        }
    }

    false
}

/// S3 oracle (L1, K1/K3/K6, T5, promises P1/P2): the user stores a credential
/// for a host written in another case with a trailing dot, then installs a
/// skill from the private https URL for that host. The git child runs with
/// the per-invocation host-gated credential helper on argv, the token rides
/// only the child's env pair, and no argv element carries the token; the
/// install lands as a real directory under the configured agent-skills base
/// and agent_config records the credential-free source.
#[laravel::test]
async fn installing_a_skill_from_a_private_https_url_uses_the_host_credential_via_env_and_never_argv(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "  GitHub.COM.  ", TOKEN)
        .await
        .assert_redirect();

    // The faked clone materializes a skill package at its destination.
    let processes = process::fake().with("git *clone *", |invocation: &process::Invocation| {
        let destination =
            std::path::PathBuf::from(invocation.arguments().last().expect("the clone destination argument"));
        std::fs::create_dir_all(&destination).expect("the clone destination");
        std::fs::write(destination.join("SKILL.md"), "# Private skill\n").expect("the SKILL.md");
        process::result()
    });

    app.post("/settings/agent-skills")
        .acting_as(&user)
        .form([
            ("name", "review"),
            ("source", "https://github.com/tacoda/kiln-skill-private"),
        ])
        .await
        .assert_redirect();

    // O14: the clone carried the host-gated credential helper on argv, the
    // plain URL, and the token only in its env — argv is clean (K1, L1).
    processes.assert_ran_where(|clone| {
        clone.command().contains("clone")
            && clone.command().contains("https://github.com/tacoda/kiln-skill-private")
            && clone.command().contains("credential.helper=")
            && clone.command().contains("host=$KILN_GIT_SOURCE_HOST")
            && clone.env("KILN_GIT_SOURCE_HOST") == Some(std::ffi::OsStr::new("github.com"))
            && clone.env("KILN_GIT_SOURCE_TOKEN") == Some(std::ffi::OsStr::new(TOKEN))
            && !clone.command().contains(TOKEN)
            && clone
                .arguments()
                .iter()
                .all(|argument| !argument.to_string_lossy().contains(TOKEN))
    });

    // O16/O17: the install landed under the configured base as a real
    // directory, and the config entry keeps the credential-free source (K6).
    let user = User::find_or_fail(user.id).await?;
    let config = support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.skills.len(), 1);
    assert_eq!(config.skills[0].name, "review");
    assert_eq!(config.skills[0].source, "https://github.com/tacoda/kiln-skill-private");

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

    let instructions = tokio::fs::read_to_string(format!("{dir}/SKILL.md")).await?;
    assert!(instructions.contains("Private skill"));

    Ok(())
}

/// S3 oracle (L1, K1/K6, T5, promises P1/P2): the same authenticated install
/// through the plugin port — the clone carries the host-gated helper and the
/// env-only token, and the package lands under the configured agent-plugins
/// base under its manifest name, readable there.
#[laravel::test]
async fn installing_a_plugin_from_a_private_https_url_uses_the_host_credential_and_lands_under_the_plugins_base(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone *", |invocation: &process::Invocation| {
        let destination =
            std::path::PathBuf::from(invocation.arguments().last().expect("the clone destination argument"));
        std::fs::create_dir_all(&destination).expect("the clone destination");
        std::fs::write(
            destination.join("kiln.agent-plugin.json"),
            r#"{"name": "release-kit", "version": "1.0.0", "instructions": "INSTRUCTIONS.md"}"#,
        )
        .expect("the manifest");
        std::fs::write(destination.join("INSTRUCTIONS.md"), "Cut releases with care.\n").expect("the instructions");
        process::result()
    });

    app.post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", "https://github.com/tacoda/kiln-plugin-private.git")])
        .await
        .assert_redirect();

    processes.assert_ran_where(|clone| {
        clone.command().contains("clone")
            && clone
                .command()
                .contains("https://github.com/tacoda/kiln-plugin-private.git")
            && clone.command().contains("credential.helper=")
            && clone.env("KILN_GIT_SOURCE_TOKEN") == Some(std::ffi::OsStr::new(TOKEN))
            && !clone.command().contains(TOKEN)
            && clone
                .arguments()
                .iter()
                .all(|argument| !argument.to_string_lossy().contains(TOKEN))
    });

    let user = User::find_or_fail(user.id).await?;
    let config = support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(config.plugins.len(), 1);
    assert_eq!(config.plugins[0].name, "release-kit");
    assert_eq!(
        config.plugins[0].source,
        "https://github.com/tacoda/kiln-plugin-private.git"
    );

    let dir = config.plugins[0].dir(user.id);
    let base = std::fs::canonicalize(common::agent_plugins_base()).expect("the plugins base");
    let canonical = std::fs::canonicalize(&dir).expect("the installed plugin dir");

    assert!(
        canonical.starts_with(&base),
        "the installed dir {canonical:?} escapes the base {base:?}"
    );

    let manifest = config.plugins[0].manifest(user.id).await?;
    assert_eq!(manifest.version, "1.0.0");
    assert_eq!(
        config.plugins[0].instructions(user.id).await?.as_deref(),
        Some("Cut releases with care.\n")
    );

    Ok(())
}

/// S3 oracle (L1, K2, K11): a skill install URL that is not an exact https
/// match for a stored host — a plain http URL on the stored host, or an https
/// URL on a host the user has no credential for — is cloned with no
/// credential helper and no credential env, so public sources behave
/// exactly as before.
#[laravel::test]
async fn a_skill_install_without_a_matching_https_credential_gets_no_credential_env_and_behaves_as_before(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone *", |invocation: &process::Invocation| {
        let destination =
            std::path::PathBuf::from(invocation.arguments().last().expect("the clone destination argument"));
        std::fs::create_dir_all(&destination).expect("the clone destination");
        std::fs::write(destination.join("SKILL.md"), "# Public skill\n").expect("the SKILL.md");
        process::result()
    });

    for (name, source) in [
        ("plain-http", "http://github.com/tacoda/kiln-skill"),
        ("other-host", "https://gitlab.com/tacoda/kiln-skill"),
    ] {
        // Each request authenticates fresh from the database, as a real
        // request does, so the second install sees the first's config.
        let user = User::find_or_fail(user.id).await?;

        app.post("/settings/agent-skills")
            .acting_as(&user)
            .form([("name", name), ("source", source)])
            .await
            .assert_redirect();
    }

    for source in [
        "http://github.com/tacoda/kiln-skill",
        "https://gitlab.com/tacoda/kiln-skill",
    ] {
        processes.assert_ran_where(|clone| {
            clone.command().contains("clone")
                && clone.command().contains(source)
                && !clone.command().contains("credential.helper=")
                && clone.env("KILN_GIT_SOURCE_TOKEN").is_none()
                && !clone.command().contains(TOKEN)
                && clone
                    .arguments()
                    .iter()
                    .all(|argument| !argument.to_string_lossy().contains(TOKEN))
        });
    }

    let user = User::find_or_fail(user.id).await?;
    let config = support::AgentConfig::for_user(user.agent_config.as_ref());

    assert_eq!(
        config.skills.len(),
        2,
        "public installs still work with no credential attached (K11)"
    );

    Ok(())
}

/// S3 oracle (K2, B5): a skill source URL with embedded user:pass@
/// credentials is refused before any clone runs — no git process carries the
/// URL, the refusal does not echo the embedded credentials, and nothing is
/// installed or recorded.
#[laravel::test]
async fn a_skill_source_with_embedded_user_credentials_is_refused_before_any_clone(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone *", "");

    let response = app
        .post("/settings/agent-skills")
        .acting_as(&user)
        .form([
            ("name", "userinfo-skill"),
            ("source", "https://user:pw@github.com/tacoda/kiln-skill-private"),
        ])
        .await;

    response.assert_status(422);
    response.assert_dont_see("user:pw@");

    assert!(
        processes
            .ran()
            .iter()
            .all(|process| !process.command().contains("clone")),
        "no clone ran for a source with embedded credentials; ran: {:?}",
        processes
            .ran()
            .iter()
            .map(|process| process.command().to_owned())
            .collect::<Vec<_>>()
    );

    assert!(
        common::agent_skill_dirs(user.id).await?.is_empty(),
        "the refused install left no directory"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "the refused install left no config entry"
    );

    Ok(())
}

/// S3 oracle (K2, B5): the same refusal on the plugin port — a plugin source
/// URL with embedded user:pass@ is refused before any clone runs.
#[laravel::test]
async fn a_plugin_source_with_embedded_user_credentials_is_refused_before_any_clone(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone *", "");

    let response = app
        .post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", "https://user:pw@github.com/tacoda/kiln-plugin-private.git")])
        .await;

    response.assert_status(422);
    response.assert_dont_see("user:pw@");

    assert!(
        processes
            .ran()
            .iter()
            .all(|process| !process.command().contains("clone")),
        "no clone ran for a source with embedded credentials; ran: {:?}",
        processes
            .ran()
            .iter()
            .map(|process| process.command().to_owned())
            .collect::<Vec<_>>()
    );

    assert!(
        common::agent_plugin_dirs(user.id).await?.is_empty(),
        "the refused install left no directory"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .plugins
            .is_empty(),
        "the refused install left no config entry"
    );

    Ok(())
}

/// S3 oracle (K7, K8, L2 with F72-F75, promises P2/P3): the user has a
/// credential for github.com and installs a skill from a private URL whose
/// clone fails with git output quoting the token (raw and percent-encoded)
/// and private IPv4 literals. The refusal names the source but carries none
/// of them, and no install directory or config entry remains.
#[laravel::test]
async fn a_failed_private_skill_install_returns_a_sanitized_error_and_leaves_no_directory_or_config_entry(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let encoded_token = TOKEN.replace('-', "%2D");
    let encoded_in_output = encoded_token.clone();
    let dirs_before = common::agent_skill_dirs(user.id).await?;

    let _processes = process::fake().with(
        "git *clone *",
        move |_invocation: &process::Invocation| {
            let output = format!(
                "fatal: could not read from the remote\ncredentials rejected: {TOKEN} / {encoded_in_output}\ntried 192.168.1.10 and 10.0.0.5\n"
            );
            process::result().exit_code(128).error_output(output)
        },
    );

    let response = app
        .post("/settings/agent-skills")
        .acting_as(&user)
        .form([
            ("name", "doomed"),
            ("source", "https://github.com/tacoda/kiln-skill-private"),
        ])
        .await;

    // O15: the refusal names the source without credentials (K8) and
    // carries no token (raw or percent-encoded) and no private IPv4 literal.
    response.assert_status(409);
    response.assert_see("https://github.com/tacoda/kiln-skill-private");
    response.assert_dont_see(TOKEN);
    response.assert_dont_see(&encoded_token);
    response.assert_dont_see("192.168.1.10");
    response.assert_dont_see("10.0.0.5");

    // K7: no directory and no config entry remain.
    assert_eq!(
        common::agent_skill_dirs(user.id).await?,
        dirs_before,
        "a failed install left no directory behind"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "a failed install left no config entry"
    );

    Ok(())
}

/// S3 oracle (K7, K8, L2, promises P2/P3): the same failed private install
/// through the plugin port — sanitized refusal, no plugin directory, no config
/// entry.
#[laravel::test]
async fn a_failed_private_plugin_install_returns_a_sanitized_error_and_leaves_no_directory_or_config_entry(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let encoded_token = TOKEN.replace('-', "%2D");
    let encoded_in_output = encoded_token.clone();
    let dirs_before = common::agent_plugin_dirs(user.id).await?;

    let _processes = process::fake().with(
        "git *clone *",
        move |_invocation: &process::Invocation| {
            let output = format!(
                "fatal: could not read from the remote\ncredentials rejected: {TOKEN} / {encoded_in_output}\ntried 169.254.7.7\n"
            );
            process::result().exit_code(128).error_output(output)
        },
    );

    let response = app
        .post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", "https://github.com/tacoda/kiln-plugin-private.git")])
        .await;

    response.assert_status(409);
    response.assert_see("https://github.com/tacoda/kiln-plugin-private.git");
    response.assert_dont_see(TOKEN);
    response.assert_dont_see(&encoded_token);
    response.assert_dont_see("169.254.7.7");

    assert_eq!(
        common::agent_plugin_dirs(user.id).await?,
        dirs_before,
        "a failed install left no directory behind"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .plugins
            .is_empty(),
        "a failed install left no config entry"
    );

    Ok(())
}

/// S3 oracle (K6, L5 with F96): a skill name carrying a dotdot segment is
/// refused and installs nothing — nothing appears under the user's install
/// directory or at the base root.
#[laravel::test]
async fn a_skill_name_with_a_dotdot_segment_is_refused_and_installs_nothing(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // A local source dir with a SKILL.md, so only the name can fail.
    let source = "storage/app/test-work/s3-dotdot-src/review";
    tokio::fs::create_dir_all(source).await?;
    tokio::fs::write(format!("{source}/SKILL.md"), "# Skill\n").await?;

    app.post("/settings/agent-skills")
        .acting_as(&user)
        .form([("name", "../escape-s3"), ("source", source)])
        .await
        .assert_status(422);

    assert!(
        common::agent_skill_dirs(user.id).await?.is_empty(),
        "the refused name left no install directory"
    );

    let root = common::agent_install_root_entries("agent-skills").await?;
    assert!(
        !root.iter().any(|entry| entry.contains("escape-s3")),
        "nothing escaped to the base root: {root:?}"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "the refused name left no config entry"
    );

    Ok(())
}

/// S3 oracle (K6, L5): a skill source directory containing a symlink that
/// escapes to a file outside the source is refused with 422, leaves no
/// install directory, records no config entry, and the escaped content
/// appears nowhere under the install base.
#[laravel::test]
async fn a_skill_source_containing_a_symlink_escape_is_refused_and_copies_nothing(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let root = std::env::current_dir()?.join("storage/app/test-work/s3-symlink-src");
    let source = root.join("review");
    let victim = root.join("victim/secret.txt");

    tokio::fs::remove_dir_all(&root).await.ok();
    tokio::fs::create_dir_all(&source).await?;
    tokio::fs::create_dir_all(victim.parent().unwrap()).await?;
    tokio::fs::write(&victim, "victim-secret-content\n").await?;
    tokio::fs::write(source.join("SKILL.md"), "# Innocent skill\n").await?;
    std::os::unix::fs::symlink(&victim, source.join("escape"))?;

    let source_arg = source.to_string_lossy().into_owned();

    let response = app
        .post("/settings/agent-skills")
        .acting_as(&user)
        .form([("name", "review"), ("source", source_arg.as_str())])
        .await;

    response.assert_status(422);

    assert!(
        common::agent_skill_dirs(user.id).await?.is_empty(),
        "the symlink source left no install directory"
    );
    assert!(
        !tree_contains(&common::agent_skills_base(), "victim-secret-content"),
        "the symlinked content was copied into the install base"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "the symlink source left no config entry"
    );

    Ok(())
}

/// S3 oracle (K6, L5 with F97): an install dir that already exists as a
/// symlink pointing outside the configured base is refused with 422, and
/// the symlink's target outside the base is never written into.
#[laravel::test]
async fn an_install_dir_that_is_a_symlink_to_outside_the_base_is_refused_and_the_target_stays_untouched(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let root = std::env::current_dir()?.join("storage/app/test-work/s3-dirlink");
    let victim = root.join("victim");
    let source = root.join("src/review");

    tokio::fs::remove_dir_all(&root).await.ok();
    tokio::fs::create_dir_all(&victim).await?;
    tokio::fs::create_dir_all(&source).await?;
    tokio::fs::write(source.join("SKILL.md"), "# Innocent skill\n").await?;

    // The install dir already exists as a symlink pointing outside the base.
    let install_dir = laravel::config()
        .app
        .storage_path(format!("agent-skills/{}/review", user.id));
    tokio::fs::create_dir_all(install_dir.parent().unwrap()).await?;
    std::os::unix::fs::symlink(&victim, &install_dir)?;

    let response = app
        .post("/settings/agent-skills")
        .acting_as(&user)
        .form([("name", "review"), ("source", source.to_string_lossy().as_ref())])
        .await;

    response.assert_status(422);

    // The target outside the base was not written into.
    let mut entries = std::fs::read_dir(&victim)?;
    assert!(
        entries.next().is_none(),
        "the symlink target outside the base stayed empty"
    );
    assert!(
        tokio::fs::metadata(install_dir.join("SKILL.md")).await.is_err(),
        "no skill file landed at the install dir"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "the symlinked install dir left no config entry"
    );

    // Leave no symlink behind for later runs.
    tokio::fs::remove_file(&install_dir).await.ok();

    Ok(())
}

/// S3 oracle (K6, L5): a plugin manifest whose name escapes the configured
/// base through the manifest rename is refused with 422, leaves nothing
/// outside the per-user directory, and records no config entry.
#[laravel::test]
async fn a_plugin_manifest_whose_name_escapes_the_base_is_refused_and_leaves_nothing_outside(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    // Pre-clean any escape left by an earlier run.
    let escape = laravel::config().app.storage_path("agent-plugins/escape-s3");
    tokio::fs::remove_dir_all(&escape).await.ok();

    let _processes = process::fake().with("git *clone *", |invocation: &process::Invocation| {
        let destination =
            std::path::PathBuf::from(invocation.arguments().last().expect("the clone destination argument"));
        std::fs::create_dir_all(&destination).expect("the clone destination");
        std::fs::write(
            destination.join("kiln.agent-plugin.json"),
            r#"{"name": "../escape-s3", "version": "1.0.0"}"#,
        )
        .expect("the manifest");
        process::result()
    });

    let response = app
        .post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", "https://github.com/tacoda/kiln-plugin-private.git")])
        .await;

    response.assert_status(422);

    assert!(
        tokio::fs::metadata(&escape).await.is_err(),
        "the manifest rename escaped the base to {escape:?}"
    );

    let root = common::agent_install_root_entries("agent-plugins").await?;
    assert!(
        !root.iter().any(|entry| entry == "escape-s3"),
        "nothing escaped to the base root: {root:?}"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .plugins
            .is_empty(),
        "the escaping manifest left no config entry"
    );

    Ok(())
}

/// S3 oracle (per-user isolation, L1/K3/K11): two users install the same
/// private skill URL — only the user with the stored host credential gets
/// the token in the clone's env (never argv), the other user's clone gets no
/// credential at all, and each install lands in that user's own directory
/// under the base.
#[laravel::test]
async fn another_users_install_uses_only_their_own_credentials_and_their_own_install_dir(
    app: Application,
) -> laravel::Result<()> {
    let owner = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;
    let other = create!(User {
        name: "Abigail",
        email: "abigail@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &owner, "github.com", TOKEN)
        .await
        .assert_redirect();
    // The other user has no credential for the host.

    let processes = process::fake().with("git *clone *", |invocation: &process::Invocation| {
        let destination =
            std::path::PathBuf::from(invocation.arguments().last().expect("the clone destination argument"));
        std::fs::create_dir_all(&destination).expect("the clone destination");
        std::fs::write(destination.join("SKILL.md"), "# Shared skill\n").expect("the SKILL.md");
        process::result()
    });

    for user in [&owner, &other] {
        app.post("/settings/agent-skills")
            .acting_as(user)
            .form([
                ("name", "review"),
                ("source", "https://github.com/tacoda/kiln-skill-private"),
            ])
            .await
            .assert_redirect();
    }

    // The owner's clone carried the token in env only; the other user's
    // clone carried no credential at all.
    processes.assert_ran_where(|clone| {
        clone.env("KILN_GIT_SOURCE_TOKEN") == Some(std::ffi::OsStr::new(TOKEN))
            && clone.command().contains("credential.helper=")
            && !clone.command().contains(TOKEN)
    });
    processes.assert_ran_where(|clone| {
        clone.command().contains("clone")
            && clone.command().contains("https://github.com/tacoda/kiln-skill-private")
            && clone.env("KILN_GIT_SOURCE_TOKEN").is_none()
            && !clone.command().contains("credential.helper=")
    });

    // Each install landed in that user's own directory under the base.
    for user in [&owner, &other] {
        let dir = laravel::config()
            .app
            .storage_path(format!("agent-skills/{}/review", user.id));
        let skill_md = tokio::fs::read_to_string(dir.join("SKILL.md")).await?;
        assert!(
            skill_md.contains("Shared skill"),
            "the install landed in user {}'s own directory",
            user.id
        );
    }

    Ok(())
}

/// S4 oracle (K2, scheme allowlist, public stimulus): import_url values with
/// a scheme outside the http(s)/file allowlist — ftp, git, ssh, and ssh with
/// embedded userinfo — are refused at validation with an inline import_url
/// error, before any network call: no git clone runs and no repository row is
/// stored, even though a credential for the URL's host exists.
#[laravel::test]
async fn import_urls_with_schemes_outside_the_allowlist_are_refused_before_any_network_call(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone --bare *", "");

    for (name, url) in [
        ("ftp-import", "ftp://x/y"),
        ("git-scheme-import", "git://github.com/tacoda/kiln"),
        ("ssh-scheme-import", "ssh://github.com/tacoda/kiln"),
        ("ssh-userinfo-import", "ssh://git@github.com/tacoda/kiln"),
    ] {
        app.post("/repositories")
            .acting_as(&user)
            .from("/repositories/new")
            .form([("name", name), ("import_url", url)])
            .await
            .assert_invalid(&["import_url"]);

        assert!(
            Repository::first_where(Repository::name.eq(name)).await?.is_none(),
            "the refused import URL {url} stored a repository row"
        );
    }

    assert!(
        processes
            .ran()
            .iter()
            .all(|process| !process.command().contains("clone")),
        "no clone ran for a refused scheme; ran: {:?}",
        processes
            .ran()
            .iter()
            .map(|process| process.command().to_owned())
            .collect::<Vec<_>>()
    );

    Ok(())
}

/// S4 oracle (K2, scheme allowlist on the install ports): a skill or plugin
/// source URL with a scheme outside http(s)/file — git, ssh, ftp — is
/// refused with 422 before any clone runs; nothing is installed or recorded.
#[laravel::test]
async fn skill_and_plugin_sources_with_schemes_outside_the_allowlist_are_refused_before_any_clone(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone *", "");

    for (name, source) in [
        ("git-scheme-skill", "git://github.com/tacoda/kiln-skill.git"),
        ("ssh-scheme-skill", "ssh://github.com/tacoda/kiln-skill.git"),
        ("ftp-skill", "ftp://github.com/tacoda/kiln-skill.git"),
    ] {
        app.post("/settings/agent-skills")
            .acting_as(&user)
            .form([("name", name), ("source", source)])
            .await
            .assert_status(422);
    }

    for source in [
        "git://github.com/tacoda/kiln-plugin.git",
        "ssh://github.com/tacoda/kiln-plugin.git",
        "ftp://github.com/tacoda/kiln-plugin.git",
    ] {
        app.post("/settings/agent-plugins")
            .acting_as(&user)
            .form([("source", source)])
            .await
            .assert_status(422);
    }

    assert!(
        processes
            .ran()
            .iter()
            .all(|process| !process.command().contains("clone")),
        "no clone ran for a refused scheme source; ran: {:?}",
        processes
            .ran()
            .iter()
            .map(|process| process.command().to_owned())
            .collect::<Vec<_>>()
    );

    assert!(
        common::agent_skill_dirs(user.id).await?.is_empty(),
        "a refused scheme source left a skill directory"
    );
    assert!(
        common::agent_plugin_dirs(user.id).await?.is_empty(),
        "a refused scheme source left a plugin directory"
    );

    let user = User::find_or_fail(user.id).await?;
    let config = support::AgentConfig::for_user(user.agent_config.as_ref());
    assert!(
        config.skills.is_empty() && config.plugins.is_empty(),
        "a refused scheme source left a config entry"
    );

    Ok(())
}

/// S4 oracle (K2, public stimulus): a skill source in scp-like form
/// (git@github.com:o/r.git) is a non-http(s) source — it is refused with
/// 422 before any clone runs, and it never receives the stored host
/// credential: no git process carries the token in its env or argv, and the
/// refusal carries no token and no private IP even when the clone output
/// would have quoted them.
#[laravel::test]
async fn an_scp_style_skill_source_is_refused_before_any_clone_and_never_receives_the_stored_credential(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let encoded_token = TOKEN.replace('-', "%2D");
    let output = format!("fatal: could not read from the remote\n{TOKEN} / {encoded_token}\ntried 192.168.1.10\n");

    let processes = process::fake().with("git *clone *", move |_invocation: &process::Invocation| {
        process::result().exit_code(128).error_output(output.clone())
    });

    let response = app
        .post("/settings/agent-skills")
        .acting_as(&user)
        .form([("name", "scp-skill"), ("source", "git@github.com:o/r.git")])
        .await;

    response.assert_status(422);
    response.assert_dont_see(TOKEN);
    response.assert_dont_see(&encoded_token);
    response.assert_dont_see("192.168.1.10");

    let ran = processes.ran();

    assert!(
        ran.iter().all(|process| !process.command().contains("clone")),
        "no clone ran for an scp-style source; ran: {:?}",
        ran.iter()
            .map(|process| process.command().to_owned())
            .collect::<Vec<_>>()
    );
    assert!(
        ran.iter().all(|process| {
            process.env("KILN_GIT_SOURCE_TOKEN").is_none()
                && !process.command().contains(TOKEN)
                && process
                    .arguments()
                    .iter()
                    .all(|argument| !argument.to_string_lossy().contains(TOKEN))
        }),
        "no process carried the stored token in env or argv"
    );

    assert!(
        common::agent_skill_dirs(user.id).await?.is_empty(),
        "the scp-style source left an install directory"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "the scp-style source left a config entry"
    );

    Ok(())
}

/// S4 oracle (L1/F63, K3, L4): the URL's host is normalized the same way as
/// the stored host — an import URL written in another case or with one
/// trailing dot still matches the stored github.com credential exactly, so
/// the clone carries the host-gated helper and the token in its env only,
/// never in argv.
#[laravel::test]
async fn an_import_url_host_written_in_any_case_or_with_a_trailing_dot_matches_the_stored_credential(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone --bare *", "");

    for (name, url) in [
        ("case-import", "https://GitHub.COM/tacoda/kiln-private"),
        ("dot-import", "https://github.com./tacoda/kiln-private"),
    ] {
        app.post("/repositories")
            .acting_as(&user)
            .from("/repositories/new")
            .form([("name", name), ("import_url", url)])
            .await
            .assert_redirect();
    }

    for url in [
        "https://GitHub.COM/tacoda/kiln-private",
        "https://github.com./tacoda/kiln-private",
    ] {
        processes.assert_ran_where(|clone| {
            clone.command().contains("clone --bare")
                && clone.command().contains(url)
                && clone.command().contains("credential.helper=")
                && clone.env("KILN_GIT_SOURCE_HOST") == Some(std::ffi::OsStr::new("github.com"))
                && clone.env("KILN_GIT_SOURCE_TOKEN") == Some(std::ffi::OsStr::new(TOKEN))
                && !clone.command().contains(TOKEN)
                && clone
                    .arguments()
                    .iter()
                    .all(|argument| !argument.to_string_lossy().contains(TOKEN))
        });
    }

    Ok(())
}

/// S4 oracle (K3/L4/F90): a port stays part of the host key — with
/// credentials stored for both github.com and github.com:8443, an import or
/// install URL on the matching port gets that port's credential, the plain
/// host gets its own, and a URL on any other port gets no credential env at
/// all and no token in argv.
#[laravel::test]
async fn a_port_in_the_source_url_is_part_of_the_host_key_for_credential_matching(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();
    common::store_git_source_credential(&app, &user, "github.com:8443", OTHER_TOKEN)
        .await
        .assert_redirect();

    let processes =
        process::fake()
            .with("git *clone --bare *", "")
            .with("git *clone *", |invocation: &process::Invocation| {
                let destination =
                    std::path::PathBuf::from(invocation.arguments().last().expect("the clone destination argument"));
                std::fs::create_dir_all(&destination).expect("the clone destination");
                std::fs::write(destination.join("SKILL.md"), "# Port skill\n").expect("the SKILL.md");
                process::result()
            });

    for (name, url) in [
        ("port-import", "https://github.com:8443/tacoda/kiln"),
        ("plain-import", "https://github.com/tacoda/kiln"),
        ("other-port-import", "https://github.com:9999/tacoda/kiln"),
    ] {
        app.post("/repositories")
            .acting_as(&user)
            .from("/repositories/new")
            .form([("name", name), ("import_url", url)])
            .await
            .assert_redirect();
    }

    app.post("/settings/agent-skills")
        .acting_as(&user)
        .form([
            ("name", "other-port-skill"),
            ("source", "https://github.com:9999/tacoda/kiln-skill"),
        ])
        .await
        .assert_redirect();

    // The URL on the stored port gets that port's credential, env only.
    processes.assert_ran_where(|clone| {
        clone.command().contains("https://github.com:8443/tacoda/kiln")
            && clone.env("KILN_GIT_SOURCE_HOST") == Some(std::ffi::OsStr::new("github.com:8443"))
            && clone.env("KILN_GIT_SOURCE_TOKEN") == Some(std::ffi::OsStr::new(OTHER_TOKEN))
            && !clone.command().contains(OTHER_TOKEN)
            && clone
                .arguments()
                .iter()
                .all(|argument| !argument.to_string_lossy().contains(OTHER_TOKEN))
    });

    // The plain host gets its own credential, not the port's.
    processes.assert_ran_where(|clone| {
        clone.command().contains("https://github.com/tacoda/kiln")
            && clone.env("KILN_GIT_SOURCE_TOKEN") == Some(std::ffi::OsStr::new(TOKEN))
            && clone.env("KILN_GIT_SOURCE_HOST") == Some(std::ffi::OsStr::new("github.com"))
    });

    // Any other port is a distinct host: no credential env, no helper, no
    // token in argv — on the import path and on the install path alike.
    for url in [
        "https://github.com:9999/tacoda/kiln",
        "https://github.com:9999/tacoda/kiln-skill",
    ] {
        processes.assert_ran_where(|clone| {
            clone.command().contains(url)
                && clone.env("KILN_GIT_SOURCE_TOKEN").is_none()
                && !clone.command().contains("credential.helper=")
                && !clone.command().contains(TOKEN)
                && !clone.command().contains(OTHER_TOKEN)
                && clone.arguments().iter().all(|argument| {
                    !argument.to_string_lossy().contains(TOKEN) && !argument.to_string_lossy().contains(OTHER_TOKEN)
                })
        });
    }

    Ok(())
}

/// S4 oracle (K2, https-only credentials): a file:// import URL passes the
/// scheme allowlist but is not https, so even with a stored credential for a
/// host the clone runs with no credential helper and no credential env, and
/// no token in argv.
#[laravel::test]
async fn a_file_url_import_never_receives_a_stored_credential(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone --bare *", "");

    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([
            ("name", "file-import"),
            ("import_url", "file:///tmp/kiln-s4-fixture.git"),
        ])
        .await
        .assert_redirect();

    processes.assert_ran_where(|clone| {
        clone.command().contains("file:///tmp/kiln-s4-fixture.git")
            && !clone.command().contains("credential.helper=")
            && clone.env("KILN_GIT_SOURCE_TOKEN").is_none()
            && !clone.command().contains(TOKEN)
            && clone
                .arguments()
                .iter()
                .all(|argument| !argument.to_string_lossy().contains(TOKEN))
    });

    Ok(())
}

/// S4 oracle (K2/K11, install path): a plugin source over plain http on a
/// host with a stored credential is cloned with no credential helper and no
/// credential env — stored credentials ride https only — and the public
/// install still works unchanged.
#[laravel::test]
async fn a_plugin_source_over_plain_http_gets_no_stored_credential(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let processes = process::fake().with("git *clone *", |invocation: &process::Invocation| {
        let destination =
            std::path::PathBuf::from(invocation.arguments().last().expect("the clone destination argument"));
        std::fs::create_dir_all(&destination).expect("the clone destination");
        std::fs::write(
            destination.join("kiln.agent-plugin.json"),
            r#"{"name": "http-plugin", "version": "1.0.0"}"#,
        )
        .expect("the manifest");
        process::result()
    });

    app.post("/settings/agent-plugins")
        .acting_as(&user)
        .form([("source", "http://github.com/tacoda/kiln-plugin.git")])
        .await
        .assert_redirect();

    processes.assert_ran_where(|clone| {
        clone.command().contains("http://github.com/tacoda/kiln-plugin.git")
            && !clone.command().contains("credential.helper=")
            && clone.env("KILN_GIT_SOURCE_TOKEN").is_none()
            && !clone.command().contains(TOKEN)
            && clone
                .arguments()
                .iter()
                .all(|argument| !argument.to_string_lossy().contains(TOKEN))
    });

    let user = User::find_or_fail(user.id).await?;
    let config = support::AgentConfig::for_user(user.agent_config.as_ref());
    assert_eq!(
        config.plugins.len(),
        1,
        "the public http install still works with no credential attached"
    );

    Ok(())
}

/// S4 oracle (K8/L2 across the whole private range, F72-F75): a forced
/// import clone failure whose git output quotes the token raw and
/// percent-encoded, echoes a userinfo URL, and names private, loopback and
/// link-local IPs produces a 409 refusal that still names the host but
/// carries none of them — and no log file under storage/logs holds the token.
#[laravel::test]
async fn a_failed_import_refusal_names_the_host_and_carries_no_token_no_userinfo_and_no_private_ip_in_any_range(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let encoded_token = TOKEN.replace('-', "%2D");
    let output = format!(
        "{TOKEN}\nfatal: could not read from the remote: credentials rejected: {TOKEN}\nhttps://{encoded_token}@github.com/o/r\nhttps://user:pw@github.com/o/r\ntried 10.1.2.3 172.16.5.4 192.168.0.1 192.168.1.10 127.0.0.1 169.254.1.1\n"
    );

    let _processes = process::fake().with("git *clone --bare *", move |_invocation: &process::Invocation| {
        process::result().exit_code(128).error_output(output.clone())
    });

    let response = app
        .post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([
            ("name", "doomed-hardening"),
            ("import_url", "https://github.com/tacoda/kiln-private"),
        ])
        .await;

    response.assert_status(409);
    // The refusal names the host (the credential-free URL).
    response.assert_see("github.com");
    // No token in any encoding, no userinfo, no private IP in any range.
    response.assert_dont_see(TOKEN);
    response.assert_dont_see(&encoded_token);
    response.assert_dont_see("user:pw@");

    for ip in [
        "10.1.2.3",
        "172.16.5.4",
        "192.168.0.1",
        "192.168.1.10",
        "127.0.0.1",
        "169.254.1.1",
    ] {
        response.assert_dont_see(ip);
    }

    // The log tree carries no token either.
    let logs = laravel::config()
        .app
        .storage_path("logs")
        .to_string_lossy()
        .into_owned();
    assert!(
        !tree_contains(&logs, TOKEN),
        "a log file under storage/logs contains the token"
    );

    Ok(())
}

/// S4 oracle (K8/L2 on the install path): a failed private skill install
/// whose git output echoes a userinfo URL and the percent-encoded token
/// produces a refusal that still names the credential-free source but
/// carries neither the userinfo nor the token in any encoding, and leaves
/// no directory or config entry.
#[laravel::test]
async fn a_failed_skill_install_refusal_strips_userinfo_and_the_percent_encoded_token_from_git_output(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::store_git_source_credential(&app, &user, "github.com", TOKEN)
        .await
        .assert_redirect();

    let encoded_token = TOKEN.replace('-', "%2D");
    let output =
        format!("fatal: authentication failed for the remote\nhttps://user:pw@github.com/o/r\n{encoded_token}\n");
    let dirs_before = common::agent_skill_dirs(user.id).await?;

    let _processes = process::fake().with("git *clone *", move |_invocation: &process::Invocation| {
        process::result().exit_code(128).error_output(output.clone())
    });

    let response = app
        .post("/settings/agent-skills")
        .acting_as(&user)
        .form([
            ("name", "doomed-s4"),
            ("source", "https://github.com/tacoda/kiln-skill-private"),
        ])
        .await;

    response.assert_status(409);
    response.assert_see("https://github.com/tacoda/kiln-skill-private");
    response.assert_dont_see(TOKEN);
    response.assert_dont_see(&encoded_token);
    response.assert_dont_see("user:pw@");

    assert_eq!(
        common::agent_skill_dirs(user.id).await?,
        dirs_before,
        "the failed install left no directory behind"
    );

    let user = User::find_or_fail(user.id).await?;
    assert!(
        support::AgentConfig::for_user(user.agent_config.as_ref())
            .skills
            .is_empty(),
        "the failed install left no config entry"
    );

    Ok(())
}

/// S4 oracle (L3 with F81/F82, K1): tokens of awkward shapes — a
/// kiln-prefixed 32-character token (F81) and one containing quotes,
/// backslashes and percent signs (F82) — round-trip through the encrypted
/// column: the raw column is ciphertext that decrypts back to the entered
/// value, and the settings page lists only the hosts, never the token values.
#[laravel::test]
async fn awkward_token_shapes_round_trip_through_the_encrypted_column_and_never_reach_the_page(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // kiln_ prefix plus exactly 32 characters (F81).
    let prefixed = "kiln_abcdefghijklmnopqrstuvwxyz012345";
    // Quotes, a backslash and a percent sign (F82).
    let awkward = "tok\"en\\with%25and'quotes";

    common::store_git_source_credential(&app, &user, "example.com", prefixed)
        .await
        .assert_redirect();
    common::store_git_source_credential(&app, &user, "example.org", awkward)
        .await
        .assert_redirect();

    let user_id = user.id as i64;
    let rows =
        laravel::db::query!("SELECT host, token FROM git_source_credentials WHERE user_id = {user_id} ORDER BY host")
            .select()
            .await?;

    let mut stored_by_host = std::collections::HashMap::new();

    for row in rows {
        let host: String = row.try_get("host")?;
        let stored: String = row.try_get("token")?;
        stored_by_host.insert(host, stored);
    }

    for (host, token) in [("example.com", prefixed), ("example.org", awkward)] {
        let stored = stored_by_host
            .get(host)
            .expect("the stored credential row for the host");
        assert_ne!(
            stored, token,
            "the raw column must be ciphertext, not the plaintext token"
        );
        assert_eq!(
            laravel::crypt::decrypt_string(stored)?,
            token,
            "the ciphertext round-trips to the entered token (L3)"
        );
    }

    let page = app.get("/settings").acting_as(&user).await;
    page.assert_ok().assert_dont_see(prefixed).assert_dont_see(awkward);
    page.assert_inertia()
        .component("Settings")
        .equals("git_source_hosts", json!(["example.com", "example.org"]));

    Ok(())
}
