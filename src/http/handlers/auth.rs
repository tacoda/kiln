use laravel::auth::Auth;
use laravel::db::{self, AnyTransaction};
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{Valid, ValidRequest};

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn show_register() -> Page {
    inertia::render("Auth/Register", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

/// Five failed attempts per minute per email and IP address, cleared on success.
pub async fn login(auth: Auth<User>, login: ValidRequest<Credentials>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);

    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth.attempt(&login.email, &login.password).await {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
}

pub async fn register(auth: Auth<User>, Valid(input): Valid<NewUser>) -> laravel::Result<Redirect> {
    let user = db::transaction(async |tx| {
        let mut user = create!(User {
            name: &input.name,
            email: &input.email,
            email_verified_at: laravel::now(),
            password: &input.password,
        })
        .await?;

        bootstrap_admin(tx, &mut user).await?;

        Ok(user)
    })
    .await?;

    auth.login(&user).remember(true).await?;

    Ok(redirect!(dashboard::show))
}

/// D2: on a fresh install the first registered user becomes the instance
/// admin — promote the new user while no admin exists yet.
async fn bootstrap_admin(tx: &mut AnyTransaction<'_>, new_user: &mut User) -> laravel::Result<()> {
    let admins = db::query!(tx, "SELECT COUNT(*) FROM users WHERE is_admin = TRUE")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    if admins == 0 {
        new_user.update().is_admin(true).await?;
    }

    Ok(())
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(crate::http::handlers::auth::show_login))
}
