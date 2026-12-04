use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::events::BuildUpdated;
use crate::models::{Build, BuildPolicy, DeployApproval, JourneyEvent, RepositoryPolicy, User};

pub async fn show(user: Authenticated<User>, build: Build) -> laravel::Result<Page> {
    user.authorize(BuildPolicy::view, &build).await?;

    let build_id = build.id;

    let pending_deploy_jobs: Vec<String> = DeployApproval::query()
        .filter(DeployApproval::build_id.eq(build.id) & DeployApproval::decision.eq("pending"))
        .pluck(DeployApproval::job)
        .await?;

    let repository = build.repository().first_or_fail().await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    // The journey entries underneath the firing.
    let journey = JourneyEvent::query()
        .filter(JourneyEvent::build_id.eq(build.id))
        .order_by(JourneyEvent::id.asc())
        .with(JourneyEvent::actor)
        .get()
        .await?;

    Ok(inertia::render(
        "Builds/Show",
        props! {
            build => inertia::lazy(async move || load_build(build_id).await)
                .live(inertia::on(&BuildUpdated { build_id })?),
            pending_deploy_jobs,
            can_write,
            journey,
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
