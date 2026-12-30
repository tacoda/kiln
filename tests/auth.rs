//! Public oracle for registration and login, extended for the
//! registration-policy observation (promise P4): POST /register enforces the
//! instance's registration mode and allowed-domain list with clear messages,
//! and GET /register carries them to the page.
//!
//! Covered DESIGN obligations: the no-invite cells of law L3 — F107 (covered
//! by the retained `users_register_and_land_on_the_dashboard`, which runs
//! under the default open mode with an empty domain list), F108, F109, F110,
//! F112. The invite cells (F111, F113–F116) belong to the invite slice's
//! oracle. Stimuli enter only through the declared boundaries GET+POST
//! /register (public) and POST /login. Payload positions used, citing the
//! registration-policy DESIGN records: O1 the name/email/password form fields of
//! POST /register (register-wire, producer src/http/handlers/auth.rs); O2 the
//! instance_settings singleton row (registration_mode, allowed_domains) —
//! fixture state written to the DB because the admin edit port lands with the
//! admin page (table from the account-admin migration); O3 the refusal
//! decision label shown on the register page (registration-closed /
//! invite-required / domain-not-allowed; register-wire consumer
//! resources/js/pages/Auth/Register.tsx); O4 the users rows created or not;
//! O5 the requester's auth state after the attempt, observed through GET /
//! with the response's cookies.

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
async fn invite_only_registration_without_an_invite_is_refused_with_a_clear_message(app: Application) -> laravel::Result<()> {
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
async fn open_registration_with_a_domain_allowlist_refuses_an_email_outside_the_list(app: Application) -> laravel::Result<()> {
    common::set_registration_policy("open", &["example.com"]).await?;

    let refused = common::attempt_registration(&app, "Taylor", "taylor@not-allowed.dev", "kiln-password").await;

    refused.assert_redirect_back_with_errors(&[]);

    app.assert_database_missing("users", json!({ "email": "taylor@not-allowed.dev" })).await;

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

    app.assert_database_has("users", json!({ "email": "taylor@example.com" })).await;

    app.get("/")
        .with_cookies_from(&registered)
        .await
        .assert_authenticated();

    Ok(())
}
