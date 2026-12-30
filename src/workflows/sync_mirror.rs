use laravel::model::update;
use laravel::process::Process;
use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::actions;
use crate::models::Mirror;

/// Pushes a repository to its second forge (GitHub or GitLab). The step
/// retries with growing backoff, so an outage on the other forge is caught up
/// automatically once it ends. The outcome lands on the mirror row — last
/// sync time on success, the error on failure — so the UI can show it inline.
#[derive(Queueable)]
pub struct SyncMirror {
    pub mirror_id: u64,
}

#[workflow(name = "mirrors.sync")]
impl SyncMirror {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("push mirror", self.push())
            .tries(5)
            .backoff([1.minutes(), 10.minutes(), 1.hours(), 6.hours()])
            .await?;

        run.step("record sync", self.record()).await?;

        Ok(())
    }

    /// The push step exhausted its retries: the error lands on the mirror
    /// row so the UI shows the failure inline, and the next sync (on the next
    /// push, or "Sync now") tries again.
    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        self.record_failure(error).await
    }
}

impl SyncMirror {
    async fn push(&self) -> laravel::Result<()> {
        let mirror = Mirror::find_or_fail(self.mirror_id).await?;

        // The token rides this process's environment, which `ps` doesn't
        // show, through a credential helper: the command line carries only
        // the variable names. The empty helper first clears any the
        // machine's git config would otherwise fall back to.
        let pushed = Process::new([
            "git",
            "-c",
            "credential.helper=",
            "-c",
            "credential.helper=!f() { echo \"username=$KILN_MIRROR_USER\"; echo \"password=$KILN_MIRROR_TOKEN\"; }; f",
            "push",
            &mirror.clean_url(),
            &format!("refs/heads/{}:refs/heads/{}", mirror.branch, mirror.branch),
        ])
        .env("KILN_MIRROR_USER", mirror.credential_user())
        .env("KILN_MIRROR_TOKEN", &*mirror.token)
        .timeout(30.minutes())
        .run()
        .await?
        .ensure_successful();

        // A failed sync lands in the history with the error — the error
        // names the masked URL, never the token.
        if let Err(error) = pushed {
            if let Some(repository) = mirror.repository().first().await? {
                crate::actions::record_journey(
                    &repository,
                    "mirror.sync_failed",
                    &format!("mirror sync to {} failed: {error}", mirror.clean_url()),
                    None,
                    None,
                    None,
                    None,
                )
                .await?;
            }

            return Err(laravel::Error::from(error));
        }

        Ok(())
    }

    async fn record(&self) -> laravel::Result<()> {
        let mut mirror = Mirror::find_or_fail(self.mirror_id).await?;

        update!(mirror {
            last_synced_at: laravel::now(),
            last_error: None,
        })
        .await?;

        if let Some(repository) = mirror.repository().first().await? {
            actions::record_journey(
                &repository,
                "mirror.synced",
                &format!("mirror synced to {}", mirror.clean_url()),
                None,
                None,
                None,
                None,
            )
            .await?;
        }

        Ok(())
    }

    async fn record_failure(&self, error: &laravel::Error) -> laravel::Result<()> {
        let mut mirror = Mirror::find_or_fail(self.mirror_id).await?;

        update!(mirror {
            last_error: Some(error.to_string()),
        })
        .await?;

        if let Some(repository) = mirror.repository().first().await? {
            actions::record_journey(
                &repository,
                "mirror.sync_failed",
                &format!("mirror sync to {} failed: {error}", mirror.clean_url()),
                None,
                None,
                None,
                None,
            )
            .await?;
        }

        Ok(())
    }
}
