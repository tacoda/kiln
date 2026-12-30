use laravel::broadcast;
use laravel::model::update;
use laravel::queue::Queueable;
use laravel::queue::job;
use laravel::stream::StreamExt;
use laravel::time::ToSpan;

use crate::models::{ChangeRequest, ConsoleRun};
use crate::support::Redactor;

/// Runs one console command in a change request's worktree: the output
/// streams to the files tab and stays on the row, a log attached to the
/// request like every other log the kiln keeps.
#[derive(Queueable)]
pub struct ConsoleRunJob {
    pub console_run_id: u64,
    /// The original, unmasked command. Transient: it lives only in the job
    /// payload until the worker consumes and deletes the job, so the shell
    /// runs the command exactly as submitted — console_runs stores only the
    /// masked form, masked again here as defense in depth.
    pub raw_command: String,
}

#[job(timeout = 2.hours())]
impl ConsoleRunJob {
    async fn handle(self) -> laravel::Result<()> {
        let run = ConsoleRun::find_or_fail(self.console_run_id).await?;

        let change_request: ChangeRequest = run.change_request().first_or_fail().await?;

        let actor = run.user().first_or_fail().await?;

        let repository = change_request.repository().first_or_fail().await?;

        // Every text the run stores or streams goes through the repository's
        // redactor first: the command on the row (already masked at insert;
        // re-masked here as defense in depth), each output chunk before
        // broadcast and accumulation, and the failure message.
        let redactor = Redactor::for_repository(&repository).await?;
        let command = redactor.mask(&run.command);

        // The command comes from someone with write access to the
        // repository, the same trust the workflow's own steps carry. The row
        // holds only the masked command; the raw one rides the job payload,
        // so the shell runs the command exactly as it was submitted.
        let mut process = crate::support::shell(&self.raw_command)
            .path(crate::support::worktree_dir(change_request.id))
            .timeout(2.hours())
            .idle_timeout(15.minutes())
            .start()?;

        let mut chunks = process.chunks();

        let mut output = String::new();

        while let Some(chunk) = chunks.next().await {
            let text = redactor.mask(&chunk.text());

            output.push_str(&text);

            if let Err(error) = broadcast::private(format!("console.{}", change_request.id))
                .send_now("console.appended", serde_json::json!({ "run": run.id, "text": text }))
                .await
            {
                tracing::warn!(console_run = run.id, %error, "couldn't stream the console line");
            }
        }

        let result = match process.wait().await {
            Ok(result) => result,
            Err(error) => {
                let message = redactor.mask(&format!("{output}\n\nkiln: the command did not finish: {error}"));

                let mut failed = run;

                update!(failed {
                    command: command.clone(),
                    output: message,
                    status: "failed".to_owned(),
                })
                .await?;

                return Err(error);
            }
        };

        let status = if result.successful() { "succeeded" } else { "failed" };

        let mut run = run;

        update!(run {
            command: command.clone(),
            output: output,
            status: status.to_owned(),
        })
        .await?;

        crate::actions::record_journey(
            &repository,
            "console.command",
            &format!("ran `{}` in the worktree — {}", command, status),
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
