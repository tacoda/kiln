use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::provider(provider).scopes(["repo"]).redirect()
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(crate::http::handlers::social::show_login)),
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create_user(&profile).await? else {
        return Ok(redirect!(crate::http::handlers::social::show_login)
            .with("status", "We couldn't confirm your GitHub email address."));
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(crate::http::handlers::repositories::index, ()))
}

async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked =
        User::first_where(User::provider.eq(profile.provider.to_string()) & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };

    if let Some(mut user) = User::first_where(User::email.eq(email)).await? {
        if user.email_verified_at.is_none() {
            update!(user {
                password: None,
                email_verified_at: laravel::now()
            })
            .await?;
        }

        if user.provider.is_none() {
            update!(user {
                provider: profile.provider.to_string(),
                provider_id: &profile.id,
            })
            .await?;
        }

        return Ok(Some(user));
    }

    let user = create!(User {
        name: profile.name.as_deref().unwrap_or(email),
        email,
        email_verified_at: laravel::now(),
        provider: profile.provider.to_string(),
        provider_id: &profile.id,
    })
    .await?;

    Ok(Some(user))
}
