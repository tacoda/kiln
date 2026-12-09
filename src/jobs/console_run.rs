use laravel::broadcast;
use laravel::model::update;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::queue::Queueable;
use laravel::queue::job;
use laravel::stream::StreamExt;
use laravel::time::ToSpan;

use crate::models::{ChangeRequest, ConsoleRun};

/// Runs one console command in a change request's worktree: the output
/// streams to the files tab and stays on the row, a log attached to the
/// request like every other log the kiln keeps.
#[derive(Queueable)]
pub struct ConsoleRunJob {
    pub console_run_id: u64,
}

#[job]
impl ConsoleRunJob {
    async fn handle(self) -> laravel::Result<()> {
        let run = ConsoleRun::find_or_fail(self.console_run_id).await?;

        let change_request: ChangeRequest = run.change_request().first_or_fail().await?;

        let actor = run.user().first_or_fail().await?;

        // The command comes from someone with write access to the
        // repository, the same trust the workflow's own steps carry.
        let mut process = Process::new(["sh", "-c", &run.command])
            .path(crate::support::worktree_dir(change_request.id))
            .idle_timeout(15.minutes())
            .start()?;

        let mut chunks = process.chunks();

        let mut output = String::new();

        while let Some(chunk) = chunks.next().await {
            let text = chunk.text().into_owned();

            output.push_str(&text);

            if let Err(error) = broadcast::private(format!("console.{}", change_request.id))
                .send_now("console.appended", serde_json::json!({ "run": run.id, "text": text }))
                .await
            {
                tracing::warn!(console_run = run.id, %error, "couldn't stream the console line");
            }
        }

        let result = process.wait().await?;

        let status = if result.successful() { "succeeded" } else { "failed" };

        let mut run = run;

        update!(run {
            output: output,
            status: status.to_owned(),
        })
        .await?;

        let repository = change_request.repository().first_or_fail().await?;

        crate::actions::record_journey(
            &repository,
            "console.command",
            &format!("ran `{}` in the worktree — {}", run.command, status),
            Some(&change_request),
            None,
            None,
            Some(&actor),
        )
        .await?;

        if let Err(error) = broadcast::private(format!("console.{}", change_request.id))
            .send_now(
                "console.finished",
                serde_json::json!({ "run": run.id, "status": status }),
            )
            .await
        {
            tracing::warn!(console_run = run.id, %error, "couldn't stream the console finish");
        }

        Ok(())
    }
}
