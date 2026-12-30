use laravel::db;
use laravel::http::{Middleware, Next, Redirect, Request, Response};

use crate::models::User;

/// The session choke point for disabled accounts (L5): any web request that
/// still authenticates a disabled account has its session invalidated and is
/// sent to the login page on that request. The disable action also deletes
/// the account's session rows (best effort); this middleware is the
/// authoritative check on any session driver.
pub struct EnsureActiveAccount;

impl Middleware for EnsureActiveAccount {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let disabled = match request.user::<User>().await? {
            Some(user) if user.disabled_at.is_some() => Some(user.id),
            _ => None,
        };

        if let Some(user_id) = disabled {
            // Log the account out: the session's data is cleared and the
            // stored row under the old ID is destroyed.
            request.session()?.invalidate()?;

            // Best effort: drop any remaining stored session rows.
            let _ = db::default_connection()?
                .query("DELETE FROM sessions WHERE user_id = $1")
                .bind(user_id as i64)
                .statement()
                .await;

            return Ok(Response::new(Redirect::to("/login")));
        }

        Ok(next.run(request).await)
    }
}
