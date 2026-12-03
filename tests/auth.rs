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
