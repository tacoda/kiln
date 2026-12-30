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
//!
//! Extended for slice S5 (promise P3): the /admin page lists users,
//! repositories, invites and the audit trail, and every admin action —
//! promote/demote with the last-admin guard, disable/enable with refusal on
//! every public auth port, password reset with a one-shot temporary
//! password, git-token revoke, and the instance settings update — runs
//! admin-authorized (403 for non-admins) and appends exactly one audit row.
//! Covered DESIGN obligations: L2 with falsifier F102 (demote-last-admin,
//! disable-last-admin, demote-then-disable-same-admin, plus the racing-demote
//! concurrency residue of D9/D11), L5 with falsifiers F124-F128 (login,
//! existing session, git token, API bearer token, re-enable), the
//! user/settings routes' part of T2/T5 (403 plus one audit row per action,
//! K6/K7), and T4 (the auth.user.is_admin prop drives the admin nav link and
//! no secret field ever serializes). Stimuli enter only through the declared
//! boundaries: GET /admin and POST /admin/users/{user}/promote, /demote,
//! /disable, /enable, /reset-password, /revoke-tokens plus POST
//! /admin/settings (admin, inside the Authenticate group), and the public
//! ports used to observe effects: POST /login, GET /, GET+POST /register,
//! POST /settings/tokens, /git/{repository}/..., /api/repositories.
//! Payload positions used: O14 the admin user-action routes
//! /admin/users/{user}/... (admin-routes boundary); O15 the
//! registration_mode + allowed_domains[] form fields of POST /admin/settings
//! (admin-routes boundary, instance_settings driven port); O16 the one-shot
//! flashed temp_password session value of the reset response, shown once on
//! GET /admin (D9); O17 users.is_admin / users.disabled_at /
//! users.git_token_hash written by admin actions (users driven port,
//! D1/D9); O18 sessions rows by user_id, deleted by disable (sessions reuse
//! note); O19 audit_events rows (actor_id, action, target_user_id) with the
//! action labels admin.user.promoted / admin.user.demoted /
//! admin.user.disabled / admin.user.enabled / admin.user.password_reset /
//! admin.user.tokens_revoked / admin.settings.updated (D7, T2/T5, K7); O20
//! the login refusal label account-disabled shown on GET /login (login-wire
//! consumer); O21 the admin page lists of users (name, email, admin,
//! disabled, created), repositories (owner, created), invites, and the audit
//! trail (Admin page, S5 target); O22 the auth.user shared prop: is_admin
//! drives the admin nav link on GET / and no secret field serializes (T4,
//! inertia-auth-user-prop agreement).

mod common;

use laravel::model::create;
use laravel::testing::prelude::*;
use sha2::Digest;

use app::models::{Repository, User};

/// L4 / F120: on a fresh instance, the first person to register becomes the
/// instance admin.
#[laravel::test]
async fn bootstrap_admin_promotes_the_first_registered_user(app: Application) -> laravel::Result<()> {
    let registered = common::register_user(&app, "Taylor", "taylor@example.com", "kiln-password").await;

    registered.assert_redirect();

    app.assert_database_count("users", 1).await;
    app.assert_database_has("users", json!({ "email": "taylor@example.com", "is_admin": true }))
        .await;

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
    app.assert_database_has("users", json!({ "email": "taylor@example.com", "is_admin": true }))
        .await;
    app.assert_database_has("users", json!({ "email": "abigail@example.com", "is_admin": false }))
        .await;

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
    app.assert_database_has("users", json!({ "id": oldest.id, "is_admin": true }))
        .await;
    app.assert_database_has("users", json!({ "id": middle.id, "is_admin": false }))
        .await;
    app.assert_database_has("users", json!({ "id": newest.id, "is_admin": false }))
        .await;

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
    let first_view = app.get("/admin").with_cookies_from(&created).acting_as(&admin).await;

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

    app.assert_database_has(
        "invites",
        json!({ "email": "jess@example.com", "created_by": admin.id }),
    )
    .await;
    app.assert_database_missing("invites", json!({ "token_hash": token }))
        .await;

    // The creation is audited.
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.invite.created" }),
    )
    .await;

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
    app.assert_database_missing("audit_events", json!({ "actor_id": user.id }))
        .await;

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
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.invite.revoked" }),
    )
    .await;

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
async fn two_concurrent_registrations_with_one_invite_create_exactly_one_account(
    app: Application,
) -> laravel::Result<()> {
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
    let refused =
        common::attempt_registration_with_invite(&app, &token, "Third", "third@example.com", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get(format!("/register?invite={token}"))
        .with_cookies_from(&refused)
        .await
        .assert_see("invite-invalid");

    app.assert_database_missing("users", json!({ "email": "third@example.com" }))
        .await;

    Ok(())
}

/// T2/K6: a signed-in non-admin is refused with 403 on every admin user
/// action and the settings route, and nothing changes — no flag flips, no
/// audit row is written for them, the stored settings stay as they were.
#[laravel::test]
async fn a_non_admin_is_refused_on_every_admin_action_and_settings_route(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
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

    common::promote_user(&app, &user, other.id).await.assert_forbidden();
    common::demote_user(&app, &user, other.id).await.assert_forbidden();
    common::disable_user(&app, &user, other.id).await.assert_forbidden();
    common::enable_user(&app, &user, other.id).await.assert_forbidden();
    common::reset_user_password(&app, &user, other.id)
        .await
        .assert_forbidden();
    common::revoke_user_git_tokens(&app, &user, other.id)
        .await
        .assert_forbidden();
    common::update_instance_settings(&app, &user, "closed", &[])
        .await
        .assert_forbidden();

    // No state changed.
    assert!(!common::user_is_admin(other.id).await?);
    assert!(!common::user_is_disabled(other.id).await?);
    assert!(common::git_token_hash_of(other.id).await?.is_none());
    app.assert_database_missing("audit_events", json!({ "actor_id": user.id }))
        .await;
    app.assert_database_count("audit_events", 0).await;
    app.assert_database_has("instance_settings", json!({ "registration_mode": "open" }))
        .await;
    assert!(common::user_is_admin(admin.id).await?);

    Ok(())
}

/// P3: the admin page lists the instance's users (with their admin and
/// disabled state), repositories (with their owner), invites, and the audit
/// trail of admin actions.
#[laravel::test]
async fn the_admin_page_lists_users_repositories_invites_and_the_audit_trail(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;
    let _repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    // One audited admin action, so the audit trail has an entry to list.
    common::create_invite(&app, &admin, None, 24).await.assert_redirect();

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("admin@example.com")
        .assert_see("taylor@example.com")
        .assert_see("kiln-demo")
        .assert_see("pending")
        .assert_see("admin.invite.created");

    Ok(())
}

/// L2 (promote path) + T2: an admin promotes another user; the account is
/// flagged admin and exactly one audit row records the action against its
/// target.
#[laravel::test]
async fn an_admin_promotes_a_user_to_admin_and_the_action_is_audited(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::promote_user(&app, &admin, user.id).await.assert_redirect();

    assert!(common::user_is_admin(user.id).await?);
    assert_eq!(common::admin_count().await?, 2);
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.user.promoted", "target_user_id": user.id }),
    )
    .await;
    app.assert_database_count("audit_events", 1).await;

    Ok(())
}

/// L2 (demote path) + T2: with two admins present, an admin demotes the
/// other; the flag clears, one admin remains, and the action is audited.
#[laravel::test]
async fn an_admin_demotes_another_admin_and_the_action_is_audited(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let second = common::create_admin("second-admin@example.com").await?;

    common::demote_user(&app, &admin, second.id).await.assert_redirect();

    assert!(!common::user_is_admin(second.id).await?);
    assert_eq!(common::admin_count().await?, 1);
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.user.demoted", "target_user_id": second.id }),
    )
    .await;
    app.assert_database_count("audit_events", 1).await;

    Ok(())
}

/// L2 / F102 (demote-last-admin): demoting the sole remaining admin is
/// refused with a message, and the instance still has exactly one admin with
/// no audit row written.
#[laravel::test]
async fn demoting_the_sole_admin_is_refused(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    let refused = common::demote_user(&app, &admin, admin.id).await;

    refused.assert_redirect_back_with_errors(&[]);
    assert!(common::user_is_admin(admin.id).await?);
    assert_eq!(common::admin_count().await?, 1);
    app.assert_database_missing("audit_events", json!({ "action": "admin.user.demoted" }))
        .await;

    Ok(())
}

/// L2 / F102 (disable-last-admin, demote-then-disable-same-admin): after a
/// refused demote, disabling the sole remaining admin is also refused; the
/// account stays admin and active and no admin action was audited.
#[laravel::test]
async fn disabling_the_sole_admin_is_refused_even_after_a_refused_demote(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    common::demote_user(&app, &admin, admin.id)
        .await
        .assert_redirect_back_with_errors(&[]);

    let refused = common::disable_user(&app, &admin, admin.id).await;

    refused.assert_redirect_back_with_errors(&[]);
    assert!(common::user_is_admin(admin.id).await?);
    assert!(!common::user_is_disabled(admin.id).await?);
    assert_eq!(common::admin_count().await?, 1);
    app.assert_database_count("audit_events", 0).await;

    Ok(())
}

/// P3 + T2: an admin disables a user; the account is marked disabled, its
/// session rows are deleted, the admin page lists it as disabled, and exactly
/// one audit row records the action.
#[laravel::test]
async fn an_admin_disables_a_user_and_the_action_is_audited(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let login = common::sign_in(&app, "taylor@example.com", "password").await;
    login.assert_redirect();
    assert!(common::session_count_for(user.id).await? >= 1);

    common::disable_user(&app, &admin, user.id).await.assert_redirect();

    assert!(common::user_is_disabled(user.id).await?);
    assert_eq!(common::session_count_for(user.id).await?, 0);
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.user.disabled", "target_user_id": user.id }),
    )
    .await;
    app.assert_database_count("audit_events", 1).await;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("taylor@example.com")
        .assert_see("disabled");

    Ok(())
}

/// L5 / F124: a disabled user posting /login with the correct password is
/// refused with the account-disabled message and stays a guest.
#[laravel::test]
async fn a_disabled_user_cannot_log_in(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::disable_user(&app, &admin, user.id).await.assert_redirect();

    let refused = app
        .post("/login")
        .form([("email", "taylor@example.com"), ("password", "password")])
        .from("/login")
        .await;

    refused.assert_redirect_back_with_errors(&[]);
    app.get("/").with_cookies_from(&refused).await.assert_guest();
    app.get("/login")
        .with_cookies_from(&refused)
        .await
        .assert_see("account-disabled");

    Ok(())
}

/// L5 / F125: a disabled user reusing an old session cookie is redirected to
/// the login page on its next request, the session row is gone, a further
/// request with the same cookie is a guest, and the disabled session cannot
/// mint a new git token.
#[laravel::test]
async fn a_disabled_users_old_session_is_invalidated_on_its_next_request(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let login = common::sign_in(&app, "taylor@example.com", "password").await;
    login.assert_redirect();
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_authenticated_as(&user);

    common::disable_user(&app, &admin, user.id).await.assert_redirect();

    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_redirect_contains("/login");

    assert_eq!(common::session_count_for(user.id).await?, 0);

    app.get("/").with_cookies_from(&login).await.assert_guest();

    // The dead session cannot register a new git token either.
    let mint = app.post("/settings/tokens").with_cookies_from(&login).await;
    mint.assert_redirect();
    app.get("/").with_cookies_from(&mint).await.assert_guest();
    assert!(common::git_token_hash_of(user.id).await?.is_none());

    Ok(())
}

/// L5 / F126: a disabled user pushing with its git token gets git's 401
/// basic-auth challenge, on both the push and the read service.
#[laravel::test]
async fn a_disabled_users_git_push_is_challenged(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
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
    let (token, _hash) = common::issue_git_token_for(&user).await?;

    common::disable_user(&app, &admin, user.id).await.assert_redirect();

    app.post(format!("/git/{}/git-receive-pack", repository.id))
        .header("authorization", common::basic_header(&token))
        .header("content-type", "application/x-git-receive-pack-request")
        .body("")
        .await
        .assert_status(401)
        .assert_header_present("www-authenticate");

    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .header("authorization", common::basic_header(&token))
        .await
        .assert_status(401)
        .assert_header_present("www-authenticate");

    Ok(())
}

/// L5 / F127: a disabled user's bearer token is refused by the JSON API with
/// 401 — the same token that was accepted before the disable.
#[laravel::test]
async fn a_disabled_users_api_token_is_refused(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;
    let (token, _hash) = common::issue_git_token_for(&user).await?;

    app.get("/api/repositories")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok();

    common::disable_user(&app, &admin, user.id).await.assert_redirect();

    app.get("/api/repositories")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(401);

    Ok(())
}

/// L5 / F128 + T2: an admin re-enables a disabled user; the account is active
/// again, the enable is audited, and the user can log in again.
#[laravel::test]
async fn an_admin_reenables_a_user_and_they_can_log_in_again(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    common::disable_user(&app, &admin, user.id).await.assert_redirect();
    assert!(common::user_is_disabled(user.id).await?);

    common::enable_user(&app, &admin, user.id).await.assert_redirect();

    assert!(!common::user_is_disabled(user.id).await?);
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.user.enabled", "target_user_id": user.id }),
    )
    .await;

    let login = common::sign_in(&app, "taylor@example.com", "password").await;
    login.assert_redirect();
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

/// P3 + T2 (D9): an admin resets a user's password; the temporary password is
/// flashed and shown on the admin page exactly once, only a hash is at rest,
/// the action is audited, the temporary password signs the user in, and the
/// old password no longer does.
#[laravel::test]
async fn an_admin_resets_a_users_password_and_the_temporary_password_is_shown_once(
    app: Application,
) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "old-password",
    })
    .await?;

    let reset = common::reset_user_password(&app, &admin, user.id).await;
    reset.assert_redirect();

    let temp_password = common::temp_password_from(&reset);

    // Shown once: the first admin page load after the reset shows it, a
    // reload does not.
    let first_view = app.get("/admin").with_cookies_from(&reset).acting_as(&admin).await;
    first_view.assert_ok().assert_see(&temp_password);

    app.get("/admin")
        .with_cookies_from(&first_view)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_dont_see(&temp_password);

    // Only a hash is at rest, never the plain temporary password.
    let stored = common::stored_password_of(user.id).await?;
    assert!(stored.is_some());
    assert_ne!(stored.as_deref(), Some(temp_password.as_str()));

    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.user.password_reset", "target_user_id": user.id }),
    )
    .await;
    app.assert_database_count("audit_events", 1).await;

    // The temporary password signs the user in; the old one does not.
    let login = common::sign_in(&app, "taylor@example.com", &temp_password).await;
    login.assert_redirect();
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_authenticated_as(&user);

    let old = common::sign_in(&app, "taylor@example.com", "old-password").await;
    app.get("/").with_cookies_from(&old).await.assert_guest();

    Ok(())
}

/// P3 + T2: an admin revokes a user's git tokens; the stored hash is cleared,
/// the action is audited, and the old token gets 401 on the API and on git.
#[laravel::test]
async fn an_admin_revokes_a_users_git_tokens_and_the_old_token_gets_401(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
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
    let (token, _hash) = common::issue_git_token_for(&user).await?;

    // The token works before the revoke.
    app.get("/api/repositories")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok();

    common::revoke_user_git_tokens(&app, &admin, user.id)
        .await
        .assert_redirect();

    assert_eq!(common::git_token_hash_of(user.id).await?, None);
    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.user.tokens_revoked", "target_user_id": user.id }),
    )
    .await;
    app.assert_database_count("audit_events", 1).await;

    app.get("/api/repositories")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(401);

    app.post(format!("/git/{}/git-receive-pack", repository.id))
        .header("authorization", common::basic_header(&token))
        .header("content-type", "application/x-git-receive-pack-request")
        .body("")
        .await
        .assert_status(401)
        .assert_header_present("www-authenticate");

    Ok(())
}

/// P3 + T2: an admin updates the instance registration settings from the
/// admin page; the stored row changes, the update is audited, and the new
/// mode takes effect on the public register port.
#[laravel::test]
async fn an_admin_updates_the_registration_settings_and_they_take_effect(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;

    common::update_instance_settings(&app, &admin, "closed", &["example.com"])
        .await
        .assert_redirect();

    app.assert_database_has("instance_settings", json!({ "registration_mode": "closed" }))
        .await;

    let domains = laravel::db::default_connection()?
        .query("SELECT allowed_domains::text FROM instance_settings")
        .scalar::<String>()
        .await?
        .unwrap_or_default();
    assert!(domains.contains("example.com"));

    app.assert_database_has(
        "audit_events",
        json!({ "actor_id": admin.id, "action": "admin.settings.updated" }),
    )
    .await;
    app.assert_database_count("audit_events", 1).await;

    // Closed mode now refuses registration on the public port.
    let refused = common::attempt_registration(&app, "Taylor", "taylor@example.com", "kiln-password").await;
    refused.assert_redirect_back_with_errors(&[]);
    app.assert_database_missing("users", json!({ "email": "taylor@example.com" }))
        .await;
    app.get("/register")
        .with_cookies_from(&refused)
        .await
        .assert_see("registration-closed");

    Ok(())
}

/// L2 (concurrency residue of D9/D11): two admins racing a demote on each
/// other through the public admin port cannot leave the instance with zero
/// admins — at least one admin row always remains.
#[laravel::test]
async fn racing_demotes_cannot_leave_the_instance_without_an_admin(app: Application) -> laravel::Result<()> {
    let first = common::create_admin("first-admin@example.com").await?;
    let second = common::create_admin("second-admin@example.com").await?;

    let one = app
        .post(format!("/admin/users/{}/demote", second.id))
        .acting_as(&first)
        .from("/admin");
    let two = app
        .post(format!("/admin/users/{}/demote", first.id))
        .acting_as(&second)
        .from("/admin");

    let (response_one, response_two) = tokio::join!(async { one.await }, async { two.await });

    response_one.assert_redirect();
    response_two.assert_redirect();

    assert!(common::admin_count().await? >= 1);

    Ok(())
}

/// T4: the shell shows the admin link only to admins (driven by the
/// auth.user.is_admin shared prop), and neither role's page ever serializes
/// the plain git token or its stored hash.
#[laravel::test]
async fn the_shell_shows_the_admin_link_only_to_admins_and_never_shows_secrets(
    app: Application,
) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;
    let (token, hash) = common::issue_git_token_for(&user).await?;

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("/admin")
        .assert_dont_see(&token)
        .assert_dont_see(&hash);

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("/admin")
        .assert_dont_see(&token)
        .assert_dont_see(&hash);

    Ok(())
}
