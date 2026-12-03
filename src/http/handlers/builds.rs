use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::events::BuildUpdated;
use crate::models::{Build, BuildPolicy, User};

pub async fn show(user: Authenticated<User>, build: Build) -> laravel::Result<Page> {
    user.authorize(BuildPolicy::view, &build).await?;

    let build_id = build.id;

    Ok(inertia::render(
        "Builds/Show",
        props! {
            build => inertia::lazy(async move || load_build(build_id).await)
                .live(inertia::on(&BuildUpdated { build_id })?),
        },
    ))
}

async fn load_build(build_id: u64) -> laravel::Result<Build> {
    Build::query()
        .with(Build::steps)
        .with(Build::repository)
        .find_or_fail(build_id)
        .await
}
