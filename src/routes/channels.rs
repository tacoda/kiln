use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Build, BuildPolicy, User};

pub fn routes(channel: &mut Channels) {
    channel.private("builds.{build}", build);
}

async fn build(build: Build, user: Authenticated<User>) -> laravel::Result<bool> {
    user.authorize(BuildPolicy::view, &build).await?;

    Ok(true)
}
