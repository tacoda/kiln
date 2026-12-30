use base64::Engine;
use laravel::prelude::*;
use laravel::str;
use sha2::{Digest, Sha256};

use crate::models::User;

const TOKEN_PREFIX: &str = "kiln_";

/// Issues a new git access token and stores only its SHA-256. The token is
/// 32 random characters, so the unkeyed hash can't be reversed. Returns the
/// plain token for the one response that may show it.
pub fn issue() -> laravel::Result<(String, String)> {
    let token = format!("{TOKEN_PREFIX}{}", str::random(32));
    let hash = hash_of(&token);

    Ok((token, hash))
}

fn hash_of(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// The hash a token is stored under, shared by the API's authentication.
pub fn hash(token: &str) -> String {
    hash_of(token)
}

/// Authenticates a token the API received, as `Bearer <token>`. A disabled
/// account's token is refused here (L5): `None` answers 401 like a missing
/// token.
pub async fn authenticate_bearer(header: &str) -> laravel::Result<Option<User>> {
    let Some(token) = header.strip_prefix("Bearer ") else {
        return Ok(None);
    };

    let hash = hash_of(token.trim());

    Ok(User::first_where(User::git_token_hash.eq(hash))
        .await?
        .filter(|user| user.disabled_at.is_none()))
}

/// Authenticates an HTTP basic authorization header. Git clients prompt for a
/// username and password, so the token may arrive in either field. A disabled
/// account's token is refused here (L5): `None` answers the 401 challenge.
pub async fn authenticate(header: &str) -> laravel::Result<Option<User>> {
    let Some(credentials) = header.strip_prefix("Basic ") else {
        return Ok(None);
    };

    let decoded = base64::engine::general_purpose::STANDARD
        .decode(credentials.trim())
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .or_abort(400)?;

    let Some((_, token)) = decoded.split_once(':') else {
        return Ok(None);
    };

    let hash = hash_of(token);

    Ok(User::first_where(User::git_token_hash.eq(hash))
        .await?
        .filter(|user| user.disabled_at.is_none()))
}
