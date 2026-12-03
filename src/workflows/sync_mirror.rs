use laravel::model::update;
use laravel::process::Process;
use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::models::{Forge, Mirror};

/// Pushes a repository to its second forge (GitHub or GitLab). The step
/// retries with growing backoff, so an outage on the other forge is caught up
/// automatically once it ends.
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
}

impl SyncMirror {
    async fn push(&self) -> laravel::Result<()> {
        let mirror = Mirror::find_or_fail(self.mirror_id).await?;

        let url = match mirror.forge {
            Forge::Github => format!("https://x-access-token:{}@{}.git", *mirror.token, mirror.remote),
            Forge::Gitlab => format!("https://oauth2:{}@{}.git", *mirror.token, mirror.remote),
        };

        // The token can appear in this machine's process list; swap in a
        // credential helper before sharing a server with untrusted users.
        Process::new(["git", "push", "--mirror", &url])
            .timeout(30.minutes())
            .run()
            .await?
            .ensure_successful()?;

        Ok(())
    }

    async fn record(&self) -> laravel::Result<()> {
        let mut mirror = Mirror::find_or_fail(self.mirror_id).await?;

        update!(mirror {
            last_synced_at: laravel::now()
        })
        .await?;

        Ok(())
    }
}
