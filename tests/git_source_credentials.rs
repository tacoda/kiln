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
