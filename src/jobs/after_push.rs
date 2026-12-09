use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::queue::job;

use crate::features;
use crate::models::{Build, BuildStatus, Mirror};
use crate::support;
use crate::workflows::{BuildPipeline, SyncMirror};

/// Starts a build for the repository's default branch after a push lands.
#[derive(Queueable)]
pub struct AfterPush {
    pub repository_id: u64,
}

#[job]
impl AfterPush {
    async fn handle(self) -> laravel::Result<()> {
        let branch = support::default_branch(self.repository_id).await?;

        if let Some(sha) = support::head_sha(self.repository_id, &branch).await?
            && self.needs_firing(&branch, &sha).await?
        {
            let build = create!(Build {
                repository_id: self.repository_id,
                branch,
                sha,
                status: BuildStatus::Queued,
                trigger: "push".to_owned(),
                inputs: None,
            })
            .await?;

            start_pipeline(&build, "push", None).await?;
        }

        // Open change requests fire on their own branches: a push to a
        // change branch starts that request's firing, whose passing makes
        // it landable.
        let open = crate::models::ChangeRequest::query()
            .filter(
                crate::models::ChangeRequest::repository_id.eq(self.repository_id)
                    & crate::models::ChangeRequest::state.eq(crate::models::ChangeRequestState::Open),
            )
            .get()
            .await?;

        for change_request in open {
            let Some(tip) = support::head_sha(self.repository_id, &change_request.head_branch).await? else {
                continue;
            };

            if self.needs_firing(&change_request.head_branch, &tip).await? {
                let build = create!(Build {
                    repository_id: self.repository_id,
                    branch: change_request.head_branch.clone(),
                    sha: tip,
                    status: BuildStatus::Queued,
                    trigger: "change_request".to_owned(),
                    inputs: None,
                })
                .await?;

                start_pipeline(&build, "change_request", None).await?;
            }
        }

        // Every push is also a chance to catch the mirror up.
        if let Some(mirror) = Mirror::query()
            .filter(Mirror::repository_id.eq(self.repository_id) & Mirror::enabled.eq(true))
            .first()
            .await?
        {
            SyncMirror { mirror_id: mirror.id }.start().await?;
        }

        Ok(())
    }

    /// Whether the branch's latest firing isn't already at this sha.
    async fn needs_firing(&self, branch: &str, sha: &str) -> laravel::Result<bool> {
        let latest = Build::query()
            .filter(Build::repository_id.eq(self.repository_id) & Build::branch.eq(branch))
            .order_by(Build::id.desc())
            .first()
            .await?;

        Ok(latest.is_none_or(|build| build.sha != sha))
    }
}

/// Starts the build pipeline with the repository owner's runner settings.
/// `trigger` names why the firing started — a push, a change request, a
/// schedule, or a person's hand on a manual run — and selects the
/// workflows that answer it.
pub async fn start_pipeline(build: &Build, trigger: &str, inputs: Option<serde_json::Value>) -> laravel::Result<()> {
    let repository = build.repository().first_or_fail().await?;

    let owner = repository.user().first_or_fail().await?;

    let runner_limit = if owner.features().active(features::beta_runners).await? {
        8
    } else {
        4
    };

    let verbose_logs = owner.features().active(features::verbose_logs).await?;

    // Workflows in the repository win; the commands JSON is the legacy
    // fallback.
    let files = support::workflow_files(build.repository_id, &build.branch).await?;

    let mut jobs = Vec::new();

    for (path, text) in &files {
        let workflow = match crate::workflows::definition::parse(path, text) {
            Ok(workflow) => workflow,
            Err(error) => {
                // A broken workflow file fails the firing loudly, with the
                // file and line named in the error.
                let mut build = build.clone();

                update!(build {
                    status: BuildStatus::Failed,
                    finished_at: Some(laravel::now()),
                })
                .await?;

                create!(crate::models::BuildStep {
                    build: &build,
                    name: "load workflows",
                    status: crate::models::StepStatus::Failed,
                    output: Some(error.to_string()),
                })
                .await?;

                return Ok(());
            }
        };

        if workflow.fires(trigger, &build.branch) {
            let is_trunk = build.branch == support::default_branch(build.repository_id).await?;

            jobs.extend(workflow.into_job_plans(is_trunk)?);
        }
    }

    let commands: Vec<String> = repository.commands.0.clone();

    if jobs.is_empty() && commands.is_empty() {
        return Ok(());
    }

    BuildPipeline {
        build_id: build.id,
        commands,
        jobs,
        runner_limit,
        verbose_logs,
        inputs,
    }
    .start()
    .unique(format!("builds.{}", build.id))
    .await?;

    Ok(())
}
