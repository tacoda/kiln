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

mod common;

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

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
