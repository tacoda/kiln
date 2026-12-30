use laravel::model::update;
use laravel::prelude::*;

use crate::events::BuildUpdated;
use crate::models::{Build, BuildStatus, BuildStep, RepositoryPolicy, StepStatus, User};
use crate::support;

/// Cancels a queued or running firing: the workflow run is stopped, pending
/// and running steps are marked cancelled, and the decision is on the record.
pub async fn store(user: Authenticated<User>, build: Build) -> laravel::Result<Redirect> {
    let repository = build.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if !matches!(build.status, BuildStatus::Queued | BuildStatus::Running) {
        return Err(support::refused("this firing is already finished").into());
    }

    if let Some(run_id) = build.run_id
        && !laravel::workflow::cancel(run_id)
            .reason(format!("cancelled by {}", user.name))
            .await?
    {
        return Err(support::refused("the run is no longer running").into());
    }

    let mut build = build;

    update!(build {
        status: BuildStatus::Cancelled,
        finished_at: Some(laravel::now()),
    })
    .await?;

    crate::actions::concurrency::release_and_start_next(&build).await?;

    let steps = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .get()
        .await?;

    for mut step in steps {
        if matches!(step.status, StepStatus::Pending | StepStatus::Running) {
            update!(step {
                status: StepStatus::Cancelled,
                finished_at: Some(laravel::now()),
            })
            .await?;
        }
    }

    crate::actions::record_journey(
        &repository,
        "firing.cancelled",
        &format!("firing #{} cancelled by {}", build.id, user.name),
        None,
        Some(&build),
        None,
        Some(&user),
    )
    .await?;

    if let Err(error) = (BuildUpdated { build_id: build.id }).dispatch().await {
        tracing::warn!(build_id = build.id, %error, "couldn't broadcast the cancellation");
    }

    Ok(redirect!(crate::http::handlers::builds::show, &build))
}
