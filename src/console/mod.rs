mod init;

use laravel::prelude::*;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::models::Mirror;
use crate::workflows::SyncMirror;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("workflow:recover").every_five_minutes();
    schedule.command("workflow:prune").daily();
    schedule.call(prune_old_builds).daily().name("prune-old-builds");
    schedule
        .call(sync_due_mirrors)
        .every_fifteen_minutes()
        .name("sync-due-mirrors");
    schedule
        .call(crate::jobs::fire_due_workflows)
        .every_minute()
        .name("fire-due-workflows");
}

/// Removes builds older than 30 days and their working directories.
pub async fn prune_old_builds() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(30.days());

    let ids: Vec<u64> = crate::models::Build::query()
        .filter(crate::models::Build::created_at.lt(&cutoff))
        .pluck(crate::models::Build::id)
        .await?;

    for id in ids {
        tokio::fs::remove_dir_all(crate::support::build_dir(id)).await.ok();
    }

    crate::models::Build::query()
        .filter(crate::models::Build::created_at.lt(&cutoff))
        .delete()
        .await?;

    Ok(())
}

/// Re-syncs every enabled mirror whose last sync is more than 15 minutes old,
/// so an outage on the other forge is caught up automatically.
pub async fn sync_due_mirrors() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(15.minutes());

    let mirrors = Mirror::query().filter(Mirror::enabled.eq(true)).get().await?;

    for mirror in mirrors {
        let due = mirror
            .last_synced_at
            .is_none_or(|last_synced_at| last_synced_at < cutoff.timestamp());

        if due {
            SyncMirror { mirror_id: mirror.id }.start().await?;
        }
    }

    Ok(())
}
