
use laravel::model::create;
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::queue::job;

use crate::features;
use crate::models::{Build, BuildStatus};
use crate::support;
use crate::workflows::BuildPipeline;

/// Starts a build for the repository's default branch after a push lands.
#[derive(Queueable)]
pub struct AfterPush {
    pub repository_id: u64,
}

#[job]
impl AfterPush {
    async fn handle(self) -> laravel::Result<()> {
        let branch = support::default_branch(self.repository_id).await?;

        let Some(sha) = support::head_sha(self.repository_id, &branch).await? else {
            return Ok(());
        };

        let build = create!(Build {
            repository_id: self.repository_id,
            branch,
            sha,
            status: BuildStatus::Queued,
        })
        .await?;

        start_pipeline(&build).await?;

        Ok(())
    }
}

/// Starts the build pipeline with the repository owner's runner settings.
pub async fn start_pipeline(build: &Build) -> laravel::Result<()> {
    let repository = build.repository().first_or_fail().await?;

    let owner = repository.user().first_or_fail().await?;

    let runner_limit = if owner.features().active(features::beta_runners).await? {
        8
    } else {
        4
    };

    let verbose_logs = owner.features().active(features::verbose_logs).await?;

    let commands: Vec<String> = repository.commands.0.clone();

    if commands.is_empty() {
        return Ok(());
    }

    BuildPipeline {
        build_id: build.id,
        commands,
        runner_limit,
        verbose_logs,
    }
    .start()
    .unique(format!("builds.{}", build.id))
    .await?;

    Ok(())
}
