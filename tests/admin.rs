//! Public oracle for slice S1 (promise P2): the instance admin role.
//!
//! Covered DESIGN obligations: L4 with falsifiers F119, F120, F121, and the
//! tests/admin.rs part of T3. Stimuli enter only through the declared
//! boundaries: POST /register (public) and the forward migration at boot,
//! driven through the real `migrate` console entry. Payload positions used:
//! O1 registration form fields name/email/password (reuse `register`,
//! src/http/handlers/auth.rs:62, extended with the bootstrap_admin
//! transaction); O2 users.is_admin / users.disabled_at (D1, contract
//! users-table-schema, producer migration
//! 2026_12_12_000000_account_admin_tables.rs); O3 the migrations-table row
//! name of that migration; O4 the audit_events / invites / instance_settings
//! tables the same migration creates (D1); O5 the `migrate --force` console
//! entry, the same path boot uses; O6 the expected admin flags from the S1
//! public oracle (expected/falsifier).
//!
//! Extended for the invite observation (promise P5): an admin creates a
//! single-use expiring invite link and sees it once, invites are listed
//! with their derived state and can be revoked, and one invite never
//! authorizes more than one registration — including under two concurrent
//! registrations. Covered DESIGN obligations: L1 with falsifier F96, and the
//! invite routes' part of T2 (admin authorization + one audit row per
//! action). Stimuli enter only through the declared boundaries (F322):
//! POST /admin/invites and POST /admin/invites/{id}/revoke (admin) plus
//! GET /admin for the list, and GET+POST /register?invite= (public).
//! Payload positions used: O7 the invite-create form fields email (optional
//! binding) and expires_in_hours of POST /admin/invites; O8 the one-shot
//! flashed invite_link session value in the invite-url-format
//! `/register?invite=kiln_invite_...` (F317/F318); O9 the invites table row
//! columns token_hash / email / expires_at / used_at / used_by / revoked_at /
//! created_by (driven port, F323, table from D1); O10 the audit_events row
//! written in the same action (D7, T2); O11 the register form fields
//! name/email/password plus the ?invite= query token on GET+POST /register
//! (register-wire, producer src/http/handlers/auth.rs, F317); O12 the
//! register page refusal label invite-invalid (register-wire consumer
//! resources/js/pages/Auth/Register.tsx, F297); O13 the admin page invite
//! list state labels pending/used/expired/revoked (F296).

mod common;

use laravel::model::create;
use laravel::testing::prelude::*;
use sha2::Digest;

use app::models::User;

/// L4 / F120: on a fresh instance, the first person to register becomes the
/// instance admin.
#[laravel::test]
async fn bootstrap_admin_promotes_the_first_registered_user(app: Application) -> laravel::Result<()> {
    let registered = common::register_user(&app, "Taylor", "taylor@example.com", "kiln-password").await;

    registered.assert_redirect();

    app.assert_database_count("users", 1).await;
    app.assert_database_has("users", json!({ "email": "taylor@example.com", "is_admin": true })).await;

    Ok(())
}

/// L4 / F121: a second registration does not create a second admin; exactly
/// one of the two registered accounts is admin.
#[laravel::test]
async fn bootstrap_admin_does_not_promote_a_second_registered_user(app: Application) -> laravel::Result<()> {
    common::register_user(&app, "Taylor", "taylor@example.com", "kiln-password")
        .await
        .assert_redirect();
    common::register_user(&app, "Abigail", "abigail@example.com", "kiln-password")
        .await
        .assert_redirect();

    app.assert_database_count("users", 2).await;
    app.assert_database_has("users", json!({ "email": "taylor@example.com", "is_admin": true })).await;
    app.assert_database_has("users", json!({ "email": "abigail@example.com", "is_admin": false })).await;

    Ok(())
}

/// L4 / F119: upgrading an instance whose three accounts predate the admin
/// role runs the pending migration over them, and only the oldest account
/// (lowest id) becomes admin — exactly one admin exists afterwards.
#[laravel::test]
async fn upgrading_the_database_promotes_only_the_oldest_existing_account(app: Application) -> laravel::Result<()> {
    // Three accounts that already exist on an instance built before the admin
    // role existed.
    let oldest = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;
    let middle = create!(User {
        name: "Abigail",
        email: "abigail@example.com",
        password: "password",
    })
    .await?;
    let newest = create!(User {
        name: "Jess",
        email: "jess@example.com",
        password: "password",
    })
    .await?;

    // Put the database back into its pre-upgrade shape: the account-admin
    // migration has not run yet.
    let db = laravel::db::default_connection()?;
    db.query("DELETE FROM migrations WHERE migration = '2026_12_12_000000_account_admin_tables'")
        .statement()
        .await?;
    db.query("ALTER TABLE users DROP COLUMN IF EXISTS is_admin")
        .statement()
        .await?;
    db.query("ALTER TABLE users DROP COLUMN IF EXISTS disabled_at")
        .statement()
        .await?;
    db.query("DROP TABLE IF EXISTS audit_events").statement().await?;
    db.query("DROP TABLE IF EXISTS invites").statement().await?;
    db.query("DROP TABLE IF EXISTS instance_settings").statement().await?;

    // The upgrade runs the pending migration over the existing accounts.
    app.command("migrate --force").await.assert_successful();

    app.assert_database_count("users", 3).await;
    app.assert_database_has("users", json!({ "id": oldest.id, "is_admin": true })).await;
    app.assert_database_has("users", json!({ "id": middle.id, "is_admin": false })).await;
    app.assert_database_has("users", json!({ "id": newest.id, "is_admin": false })).await;

    Ok(())
}

/// P5: an admin creates an email-bound invite with a one-hour expiry and
/// sees the full link exactly once — the create response flashes it, the
/// first admin page load shows it, and a reload does not. Only the token's
/// SHA-256 is at rest, the invite is listed as pending for its email, and
/// the creation is audited (T2).
#[laravel::test]
async fn an_admin_creates_an_invite_and_sees_the_link_exactly_once(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    let created = common::create_invite(&app, &admin, Some("jess@example.com"), 1).await;

    created.assert_redirect();

    let token = common::invite_token_from(&created);

    // The link is flashed once: the first load of the admin page shows it.
    let first_view = app
        .get("/admin")
        .with_cookies_from(&created)
        .acting_as(&admin)
        .await;

    first_view
        .assert_ok()
        .assert_see(&token)
        .assert_see("jess@example.com")
        .assert_see("pending");

    // A reload does not show it again.
    app.get("/admin")
        .with_cookies_from(&first_view)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_dont_see(&token);

    // Only the SHA-256 of the token is at rest, never the plain link.
    let stored_hash = laravel::db::default_connection()?
        .query("SELECT token_hash FROM invites")
        .scalar::<String>()
        .await?;

    let expected_hash = hex::encode(sha2::Sha256::digest(token.as_bytes()));

    assert_eq!(stored_hash.as_deref(), Some(expected_hash.as_str()));

    app.assert_database_has("invites", json!({ "email": "jess@example.com", "created_by": admin.id })).await;
    app.assert_database_missing("invites", json!({ "token_hash": token })).await;

    // The creation is audited.
    app.assert_database_has("audit_events", json!({ "actor_id": admin.id, "action": "admin.invite.created" })).await;

    Ok(())
}

/// T2: the invite routes are admin-only — a non-admin gets 403 on the admin
/// page, on invite creation, and on revoke, and nothing changes.
#[laravel::test]
async fn a_non_admin_cannot_reach_the_invite_routes(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let created = common::create_invite(&app, &admin, Some("jess@example.com"), 1).await;
    created.assert_redirect();

    let invite_id = common::latest_invite_id().await?;

    app.get("/admin").acting_as(&user).await.assert_forbidden();

    common::create_invite(&app, &user, None, 1).await.assert_forbidden();

    common::revoke_invite(&app, &user, invite_id).await.assert_forbidden();

    // No state changed: still exactly one invite, not revoked, and the
    // non-admin wrote no audit row.
    app.assert_database_count("invites", 1).await;
    assert!(!common::invite_is_revoked(invite_id).await?);
    app.assert_database_missing("audit_events", json!({ "actor_id": user.id })).await;

    Ok(())
}

/// P5: an admin revokes an invite; it is listed as revoked and the
/// revocation is audited (T2).
#[laravel::test]
async fn an_admin_revokes_an_invite_and_it_is_listed_as_revoked(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    let created = common::create_invite(&app, &admin, None, 24).await;
    created.assert_redirect();

    let invite_id = common::latest_invite_id().await?;

    let revoked = common::revoke_invite(&app, &admin, invite_id).await;
    revoked.assert_redirect();

    assert!(common::invite_is_revoked(invite_id).await?);
    app.assert_database_has("audit_events", json!({ "actor_id": admin.id, "action": "admin.invite.revoked" })).await;

    app.get("/admin")
        .with_cookies_from(&revoked)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("revoked");

    Ok(())
}

/// L1: after one account registers through an invite, the invite is listed
/// as used and names exactly that account.
#[laravel::test]
async fn a_used_invite_is_listed_as_used_and_names_the_account_it_created(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    let created = common::create_invite(&app, &admin, Some("taylor@example.com"), 1).await;
    let token = common::invite_token_from(&created);

    let registered =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@example.com", "kiln-password").await;

    registered.assert_redirect();

    app.get("/").with_cookies_from(&registered).await.assert_authenticated();

    let invite_id = common::latest_invite_id().await?;
    let (used_by, used) = common::invite_consumption(invite_id).await?;

    assert!(used);

    let taylor = User::first_where(User::email.eq("taylor@example.com")).await?.unwrap();

    assert_eq!(used_by, Some(taylor.id));

    app.get("/admin").acting_as(&admin).await.assert_ok().assert_see("used");

    Ok(())
}

/// P5: an invite is listed as expired once its expiry has passed.
#[laravel::test]
async fn an_expired_invite_is_listed_as_expired(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    common::create_invite(&app, &admin, Some("jess@example.com"), 1)
        .await
        .assert_redirect();

    app.travel(2.hours());

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("expired");

    Ok(())
}

/// L1 / F96: two registrations race on one invite token through the public
/// register port; exactly one account is created, the invite is consumed
/// exactly once by that account, and a later attempt with the same token is
/// refused.
#[laravel::test]
async fn two_concurrent_registrations_with_one_invite_create_exactly_one_account(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    let created = common::create_invite(&app, &admin, None, 1).await;
    let token = common::invite_token_from(&created);

    let first = app.post(format!("/register?invite={token}")).form([
        ("name", "First"),
        ("email", "first@example.com"),
        ("password", "kiln-password"),
    ]);
    let second = app.post(format!("/register?invite={token}")).form([
        ("name", "Second"),
        ("email", "second@example.com"),
        ("password", "kiln-password"),
    ]);

    let (_first, _second) = tokio::join!(async { first.await }, async { second.await });

    // Exactly one of the two racing registrations created an account.
    let db = laravel::db::default_connection()?;

    let winners = db
        .query("SELECT COUNT(*) FROM users WHERE email IN ('first@example.com', 'second@example.com')")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    assert_eq!(winners, 1);

    // The invite was consumed exactly once, by the account that exists.
    let invite_id = common::latest_invite_id().await?;
    let (used_by, used) = common::invite_consumption(invite_id).await?;

    assert!(used);

    let consumed = db
        .query("SELECT COUNT(*) FROM users WHERE id = $1")
        .bind(used_by.unwrap_or(0) as i64)
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    assert_eq!(consumed, 1);

    // A later attempt with the same token is refused and creates nothing.
    let refused = common::attempt_registration_with_invite(&app, &token, "Third", "third@example.com", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get(format!("/register?invite={token}"))
        .with_cookies_from(&refused)
        .await
        .assert_see("invite-invalid");

    app.assert_database_missing("users", json!({ "email": "third@example.com" })).await;

    Ok(())
}
