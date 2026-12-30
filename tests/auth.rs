//! Public oracle for registration and login, extended for the
//! registration-policy observation (promise P4): POST /register enforces the
//! instance's registration mode and allowed-domain list with clear messages,
//! and GET /register carries them to the page. Also extended for the
//! invite observation (promise P5): GET+POST /register?invite= validates the
//! invite, consumes it on accept, and shows invite-invalid for an unknown,
//! used, revoked, expired, or email-mismatched token.
//!
//! Covered DESIGN obligations: the no-invite cells of law L3 — F107 (covered
//! by the retained `users_register_and_land_on_the_dashboard`, which runs
//! under the default open mode with an empty domain list), F108, F109, F110,
//! F112 — and the invite cells F111, F113, F114, F115, F116 plus the
//! reuse-after-use / expired-after-expiry / revoked-then-attempt sequence of
//! L1/F96. Stimuli enter only through the declared boundaries GET+POST
//! /register?invite= (public), POST /login, and the admin invite-create and
//! revoke ports used only to set up invite fixture state. Payload positions
//! used, citing the registration-policy and invite DESIGN records: O1 the
//! name/email/password form fields of POST /register (register-wire,
//! producer src/http/handlers/auth.rs); O2 the instance_settings singleton
//! row (registration_mode, allowed_domains) — fixture state written to the
//! DB because the admin edit port lands with the admin page (table from the
//! account-admin migration); O3 the refusal decision label shown on the
//! register page (registration-closed / invite-required / domain-not-allowed
//! / invite-invalid; register-wire consumer
//! resources/js/pages/Auth/Register.tsx); O4 the users rows created or not;
//! O5 the requester's auth state after the attempt, observed through GET /
//! with the response's cookies; O6 the ?invite= query token on GET+POST
//! /register (invite-url-format `/register?invite=kiln_invite_...`, F317/F318,
//! carried by the flashed link); O7 the invites table row consumed by an
//! accepted registration (used_at / used_by, driven port F323); O8 the
//! invite-create and revoke admin ports (POST /admin/invites,
//! POST /admin/invites/{id}/revoke) used as fixture ports only.

mod common;

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn users_register_and_land_on_the_dashboard(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("password", "kiln-password"),
        ])
        .await
        .assert_redirect();

    let register = app
        .post("/register")
        .form([
            ("name", "Abigail"),
            ("email", "abigail@example.com"),
            ("password", "kiln-password"),
        ])
        .await;

    register.assert_redirect();

    app.get("/").with_cookies_from(&register).await.assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn emails_must_be_unique(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/register")
        .form([
            ("name", "Impostor"),
            ("email", "taylor@example.com"),
            ("password", "kiln-password"),
        ])
        .from("/register")
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let login = app
        .post("/login")
        .form([("email", "taylor@example.com"), ("password", "password")])
        .await;

    login.assert_redirect();

    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_authenticated_as(&user);

    let logout = app.post("/logout").with_cookies_from(&login).await;

    logout.assert_redirect();

    app.get("/").with_cookies_from(&logout).await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn failed_logins_get_throttled(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", "taylor@example.com"), ("password", "wrong")])
            .from("/login")
            .await
            .assert_redirect();
    }

    app.post("/login")
        .form([("email", "taylor@example.com"), ("password", "password")])
        .await
        .assert_too_many_requests();

    app.travel(2.minutes());

    app.post("/login")
        .form([("email", "taylor@example.com"), ("password", "password")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn signed_in_users_skip_the_auth_pages(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.get("/login").acting_as(&user).await.assert_redirect();

    app.get("/register").acting_as(&user).await.assert_redirect();

    Ok(())
}

/// L3 / F112: with the instance set to closed registration, the public
/// registration page refuses a well-formed registration with the
/// registration-closed message — no account is created and the requester
/// stays a guest.
#[laravel::test]
async fn closed_registration_refuses_new_accounts_with_a_clear_message(app: Application) -> laravel::Result<()> {
    common::set_registration_policy("closed", &[]).await?;

    let refused = common::attempt_registration(&app, "Taylor", "taylor@example.com", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_count("users", 0).await;

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get("/register")
        .with_cookies_from(&refused)
        .await
        .assert_see("registration-closed");

    Ok(())
}

/// L3 / F110: with registration set to invite-only, posting without an invite
/// is refused with the invite-required message — no account is created and
/// the requester stays a guest.
#[laravel::test]
async fn invite_only_registration_without_an_invite_is_refused_with_a_clear_message(
    app: Application,
) -> laravel::Result<()> {
    common::set_registration_policy("invite", &[]).await?;

    let refused = common::attempt_registration(&app, "Taylor", "taylor@example.com", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_count("users", 0).await;

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get("/register")
        .with_cookies_from(&refused)
        .await
        .assert_see("invite-required");

    Ok(())
}

/// L3 / F109: in open mode with an allowed-domain list, an email outside the
/// list is refused with the domain-not-allowed message — no account is created
/// and the requester stays a guest.
#[laravel::test]
async fn open_registration_with_a_domain_allowlist_refuses_an_email_outside_the_list(
    app: Application,
) -> laravel::Result<()> {
    common::set_registration_policy("open", &["example.com"]).await?;

    let refused = common::attempt_registration(&app, "Taylor", "taylor@not-allowed.dev", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_missing("users", json!({ "email": "taylor@not-allowed.dev" }))
        .await;

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get("/register")
        .with_cookies_from(&refused)
        .await
        .assert_see("domain-not-allowed");

    Ok(())
}

/// L3 / F108: in open mode with an allowed-domain list, an email on a listed
/// domain registers and lands signed in on the dashboard.
#[laravel::test]
async fn open_registration_with_a_domain_allowlist_accepts_a_listed_domain(app: Application) -> laravel::Result<()> {
    common::set_registration_policy("open", &["example.com"]).await?;

    let registered = common::attempt_registration(&app, "Taylor", "taylor@example.com", "kiln-password").await;

    registered.assert_redirect();

    app.assert_database_has("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.get("/").with_cookies_from(&registered).await.assert_authenticated();

    Ok(())
}

/// L3 / F111: in invite-only mode, a valid invite still allows registration —
/// the account is created, the person lands signed in, and the invite is
/// consumed.
#[laravel::test]
async fn invite_only_registration_with_a_valid_invite_creates_the_account(app: Application) -> laravel::Result<()> {
    common::set_registration_policy("invite", &[]).await?;

    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, None, 1).await;
    let token = common::invite_token_from(&created);

    let registered =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@example.com", "kiln-password").await;

    registered.assert_redirect();

    app.assert_database_has("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.get("/").with_cookies_from(&registered).await.assert_authenticated();

    let (used_by, used) = common::invite_consumption(common::latest_invite_id().await?).await?;

    assert!(used);
    assert!(used_by.is_some());

    Ok(())
}

/// L3 / F113: closed mode still accepts a valid invite, so an admin can
/// always add people to a closed instance.
#[laravel::test]
async fn closed_registration_with_a_valid_invite_creates_the_account(app: Application) -> laravel::Result<()> {
    common::set_registration_policy("closed", &[]).await?;

    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, None, 1).await;
    let token = common::invite_token_from(&created);

    let registered =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@example.com", "kiln-password").await;

    registered.assert_redirect();

    app.assert_database_has("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.get("/").with_cookies_from(&registered).await.assert_authenticated();

    Ok(())
}

/// L3: the domain allowlist applies only to open-mode registrations without
/// an invite; a valid invite authorizes any email in any mode.
#[laravel::test]
async fn a_valid_invite_allows_registration_even_outside_the_domain_allowlist(app: Application) -> laravel::Result<()> {
    common::set_registration_policy("invite", &["example.com"]).await?;

    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, None, 1).await;
    let token = common::invite_token_from(&created);

    let registered =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@not-allowed.dev", "kiln-password")
            .await;

    registered.assert_redirect();

    app.assert_database_has("users", json!({ "email": "taylor@not-allowed.dev" }))
        .await;

    app.get("/").with_cookies_from(&registered).await.assert_authenticated();

    Ok(())
}

/// L3 / F114: an unknown invite token is refused with the invite-invalid
/// message — no account is created and the requester stays a guest.
#[laravel::test]
async fn registering_with_an_unknown_invite_token_is_refused_with_a_clear_message(
    app: Application,
) -> laravel::Result<()> {
    let refused = common::attempt_registration_with_invite(
        &app,
        "kiln_invite_unknown",
        "Taylor",
        "taylor@example.com",
        "kiln-password",
    )
    .await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_missing("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get("/register?invite=kiln_invite_unknown")
        .with_cookies_from(&refused)
        .await
        .assert_see("invite-invalid");

    Ok(())
}

/// L1 / F96 (reuse-after-use) + L3 / F114: a second registration with an
/// already-used invite is refused with invite-invalid; no second account is
/// created and the invite still names only the first account.
#[laravel::test]
async fn registering_twice_with_one_invite_creates_only_the_first_account(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, None, 1).await;
    let token = common::invite_token_from(&created);

    let first =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@example.com", "kiln-password").await;
    first.assert_redirect();

    let second =
        common::attempt_registration_with_invite(&app, &token, "Abigail", "abigail@example.com", "kiln-password").await;

    second.assert_redirect_back_with_errors(&[]);

    app.assert_database_missing("users", json!({ "email": "abigail@example.com" }))
        .await;

    app.get("/").with_cookies_from(&second).await.assert_guest();

    app.get(format!("/register?invite={token}"))
        .with_cookies_from(&second)
        .await
        .assert_see("invite-invalid");

    let invite_id = common::latest_invite_id().await?;
    let (used_by, used) = common::invite_consumption(invite_id).await?;

    assert!(used);
    app.assert_database_has(
        "users",
        json!({ "email": "taylor@example.com", "id": used_by.unwrap_or(0) }),
    )
    .await;

    Ok(())
}

/// L1 / F96 (revoked-then-attempt) + L3 / F114: a revoked invite no longer
/// authorizes registration, and the refusal does not consume it.
#[laravel::test]
async fn registering_with_a_revoked_invite_is_refused_with_a_clear_message(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, None, 24).await;
    let token = common::invite_token_from(&created);

    let invite_id = common::latest_invite_id().await?;
    common::revoke_invite(&app, &admin, invite_id).await.assert_redirect();

    let refused =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@example.com", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_missing("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get(format!("/register?invite={token}"))
        .with_cookies_from(&refused)
        .await
        .assert_see("invite-invalid");

    let (_, used) = common::invite_consumption(invite_id).await?;
    assert!(!used);

    Ok(())
}

/// L1 / F96 (expired-after-expiry) + L3 / F114: once the invite's expiry
/// has passed it no longer authorizes registration, and the refusal does
/// not consume it.
#[laravel::test]
async fn registering_with_an_expired_invite_is_refused_with_a_clear_message(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, None, 1).await;
    let token = common::invite_token_from(&created);

    app.travel(2.hours());

    let refused =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@example.com", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_missing("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get(format!("/register?invite={token}"))
        .with_cookies_from(&refused)
        .await
        .assert_see("invite-invalid");

    let invite_id = common::latest_invite_id().await?;
    let (_, used) = common::invite_consumption(invite_id).await?;
    assert!(!used);

    Ok(())
}

/// L3 / F115: an email-bound invite refuses a different email with
/// invite-invalid, and the refusal does not consume the invite.
#[laravel::test]
async fn an_email_bound_invite_refuses_a_mismatched_email(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, Some("jess@example.com"), 1).await;
    let token = common::invite_token_from(&created);

    let refused =
        common::attempt_registration_with_invite(&app, &token, "Taylor", "taylor@example.com", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_missing("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.get("/").with_cookies_from(&refused).await.assert_guest();

    app.get(format!("/register?invite={token}"))
        .with_cookies_from(&refused)
        .await
        .assert_see("invite-invalid");

    let invite_id = common::latest_invite_id().await?;
    let (_, used) = common::invite_consumption(invite_id).await?;
    assert!(!used);

    Ok(())
}

/// L3 / F116: an email-bound invite allows the matching email; the account
/// is created, the person lands signed in, and the invite is consumed.
#[laravel::test]
async fn an_email_bound_invite_allows_the_matching_email(app: Application) -> laravel::Result<()> {
    let admin = common::create_admin("admin@example.com").await?;
    let created = common::create_invite(&app, &admin, Some("jess@example.com"), 1).await;
    let token = common::invite_token_from(&created);

    let registered =
        common::attempt_registration_with_invite(&app, &token, "Jess", "jess@example.com", "kiln-password").await;

    registered.assert_redirect();

    app.assert_database_has("users", json!({ "email": "jess@example.com" }))
        .await;

    app.get("/").with_cookies_from(&registered).await.assert_authenticated();

    let (used_by, used) = common::invite_consumption(common::latest_invite_id().await?).await?;

    assert!(used);
    assert!(used_by.is_some());

    Ok(())
}

/// The register page itself reports an invalid invite token: visiting it
/// with an unknown token shows the invite-invalid message.
#[laravel::test]
async fn the_register_page_reports_an_invalid_invite_token(app: Application) -> laravel::Result<()> {
    app.get("/register?invite=kiln_invite_unknown")
        .await
        .assert_see("invite-invalid");

    Ok(())
}
