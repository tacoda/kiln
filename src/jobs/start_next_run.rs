use laravel::queue::Queueable;
use laravel::queue::job;

use crate::actions::concurrency;

/// Advances a concurrency group after its active run finishes.
#[derive(Queueable)]
pub struct StartNextRun {
    pub repository_id: u64,
    pub group: String,
}

#[job]
impl StartNextRun {
    async fn handle(self) -> laravel::Result<()> {
        concurrency::start_next(self.repository_id, &self.group).await
    }
}
