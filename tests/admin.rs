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

mod common;

use laravel::model::create;
use laravel::testing::prelude::*;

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
