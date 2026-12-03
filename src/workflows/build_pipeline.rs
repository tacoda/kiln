use laravel::broadcast;
use laravel::mail;
use laravel::model::{create, update};
use laravel::process::{Process, ProcessResult, RunningProcess};
use laravel::queue::Queueable;
use laravel::stream::StreamExt;
use laravel::task;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions::{build_status, report};
use crate::events::BuildUpdated;
use crate::mail::BuildFailed;
use crate::models::{Build, BuildStatus, BuildStep, StepStatus};
use crate::support::{build_dir, repository_dir};

/// Runs one build: fetches the repository, runs its commands in parallel, and
/// reports the result back to any GitHub mirror.
#[derive(Queueable)]
pub struct BuildPipeline {
    pub build_id: u64,
    pub commands: Vec<String>,
    /// Max commands running at once. Beta runners run 8, the stable pool runs 4.
    pub runner_limit: usize,
    /// Verbose builds keep every log line; sampled builds keep the tail only.
    pub verbose_logs: bool,
}

#[workflow(name = "builds.pipeline")]
impl BuildPipeline {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("report pending status", self.report_status("pending", "build queued"))
            .tries(3)
            .backoff([2.seconds(), 10.seconds()])
            .await?;

        run.step("prepare", self.prepare(run)).await?;

        run.step("fetch source", self.fetch_source())
            .tries(3)
            .backoff([2.seconds(), 10.seconds()])
            .await?;

        // `task::map` returns the first step's error and cancels the other
        // in-flight commands, which fails the run and calls `failed` below.
        task::map(
            self.commands.iter().enumerate(),
            self.runner_limit,
            async |(index, command)| {
                run.step(
                    command_step_name(index),
                    self.run_command(index, command.to_owned()),
                )
                .await
            },
        )
        .await?;

        run.step("report success status", self.report_status("success", "build passed"))
            .tries(3)
            .backoff([2.seconds(), 10.seconds()])
            .await?;

        run.step("finish", self.finish(BuildStatus::Succeeded)).await?;

        Ok(())
    }

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let mut build = Build::find_or_fail(self.build_id).await?;

        update!(build {
            status: BuildStatus::Failed,
            finished_at: Some(laravel::now()),
        })
        .await?;

        if let Err(error) = (BuildUpdated { build_id: build.id }).dispatch().await {
            tracing::warn!(build_id = build.id, %error, "couldn't broadcast the build update");
        }

        if let Err(report_error) = report(&build, "failure", "build failed").await {
            tracing::warn!(build_id = build.id, %report_error, "couldn't report the failure to the mirror");
        }

        let repository = build.repository().first_or_fail().await?;
        let owner = repository.user().first_or_fail().await?;

        mail::to(&owner.email)
            .send(BuildFailed {
                build_id: build.id,
                repository: repository.name.clone(),
                branch: build.branch.clone(),
                error: error.to_string(),
            })
            .await?;

        Ok(())
    }
}

impl BuildPipeline {
    async fn report_status(&self, state: &str, description: &str) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;

        build_status::report(&build, state, description).await
    }

    async fn prepare(&self, run: &Run) -> laravel::Result<()> {
        let mut build = Build::find_or_fail(self.build_id).await?;

        update!(build {
            status: BuildStatus::Running,
            started_at: Some(laravel::now()),
            run_id: Some(run.id()),
        })
        .await?;

        let mut names = vec!["fetch source".to_owned()];
        names.extend((0..self.commands.len()).map(command_step_name));

        for name in names {
            create!(BuildStep {
                build: &build,
                name,
                status: StepStatus::Pending,
            })
            .await?;
        }

        if let Err(error) = (BuildUpdated { build_id: build.id }).dispatch().await {
            tracing::warn!(build_id = build.id, %error, "couldn't broadcast the build update");
        }

        Ok(())
    }

    async fn fetch_source(&self) -> laravel::Result<()> {
        let build = Build::find_or_fail(self.build_id).await?;
        let dir = build_dir(build.id);

        tokio::fs::remove_dir_all(&dir).await.ok();

        let mut process = Process::new([
            "git",
            "clone",
            "--branch",
            &build.branch,
            &repository_dir(build.repository_id),
            &dir,
        ])
        .timeout(10.minutes())
        .start()?;

        self.stream("fetch source", &mut process).await?;

        let result = process.wait().await?;

        self.finish_step("fetch source", &result).await?;

        result.ensure_successful()?;

        Ok(())
    }

    async fn run_command(&self, index: usize, command: String) -> laravel::Result<()> {
        let name = command_step_name(index);

        let mut step = step_row(self.build_id, &name).await?;

        update!(step {
            status: StepStatus::Running,
            started_at: Some(laravel::now()),
        })
        .await?;

        // The command comes from the repository's owner, so `sh -c` is trusted
        // here; pass user input as separate arguments instead.
        let mut process = Process::new(["sh", "-c", &command])
            .path(build_dir(self.build_id))
            .idle_timeout(15.minutes())
            .start()?;

        self.stream(&name, &mut process).await?;

        let result = process.wait().await?;

        self.finish_step(&name, &result).await?;

        result.ensure_successful()?;

        Ok(())
    }

    async fn finish(&self, status: BuildStatus) -> laravel::Result<()> {
        let mut build = Build::find_or_fail(self.build_id).await?;

        update!(build {
            status: status,
            finished_at: Some(laravel::now()),
        })
        .await?;

        if let Err(error) = (BuildUpdated { build_id: build.id }).dispatch().await {
            tracing::warn!(build_id = build.id, %error, "couldn't broadcast the build update");
        }

        Ok(())
    }

    async fn stream(&self, step_name: &str, process: &mut RunningProcess) -> laravel::Result<()> {
        let mut chunks = process.chunks();

        while let Some(chunk) = chunks.next().await {
            let text = chunk.text().to_owned();

            // Log streaming is best effort: a Reverb outage slows the
            // dashboard down, but the build itself must keep going.
            if let Err(error) = broadcast::private(format!("builds.{}", self.build_id))
                .send_now("log.appended", serde_json::json!({ "step": step_name, "text": text }))
                .await
            {
                tracing::warn!(build_id = self.build_id, %error, "couldn't stream the log line");
            }

            self.append_output(step_name, &text).await?;
        }

        Ok(())
    }

    async fn append_output(&self, step_name: &str, text: &str) -> laravel::Result<()> {
        let mut step = step_row(self.build_id, step_name).await?;

        let mut output = step.output.clone().unwrap_or_default();
        output.push_str(text);

        if !self.verbose_logs {
            truncate_tail(&mut output, 4_000);
        }

        update!(step { output: output }).await?;

        Ok(())
    }

    async fn finish_step(&self, step_name: &str, result: &ProcessResult) -> laravel::Result<()> {
        let mut step = step_row(self.build_id, step_name).await?;

        let status = if result.successful() {
            StepStatus::Succeeded
        } else {
            StepStatus::Failed
        };

        update!(step {
            status: status,
            finished_at: Some(laravel::now()),
        })
        .await?;

        Ok(())
    }
}

async fn step_row(build_id: u64, name: &str) -> laravel::Result<BuildStep> {
    BuildStep::query()
        .filter(BuildStep::build_id.eq(build_id) & BuildStep::name.eq(name))
        .first_or_fail()
        .await
}

fn command_step_name(index: usize) -> String {
    format!("command {index}")
}

fn truncate_tail(output: &mut String, max_chars: usize) {
    let length = output.chars().count();

    if length <= max_chars {
        return;
    }

    *output = output.chars().skip(length - max_chars).collect();
}
