use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::jobs::StartNextRun;
use crate::models::{Build, BuildStatus, ConcurrencyLock};

/// Tries to make `build` the active run in its concurrency group. A build
/// without a group is always free.
pub async fn try_acquire(build: &Build) -> laravel::Result<bool> {
    let Some(group) = &build.concurrency_group else {
        return Ok(true);
    };

    let existing = ConcurrencyLock::query()
        .filter(ConcurrencyLock::repository_id.eq(build.repository_id) & ConcurrencyLock::group.eq(group))
        .first()
        .await?;

    if let Some(lock) = existing {
        return acquired_or_replace(build, lock).await;
    }

    match create!(ConcurrencyLock {
        repository_id: build.repository_id,
        group: group.clone(),
        build_id: build.id,
    })
    .await
    {
        Ok(_) => Ok(true),
        Err(_) => {
            // Another worker inserted the row first.
            let Some(lock) = ConcurrencyLock::query()
                .filter(ConcurrencyLock::repository_id.eq(build.repository_id) & ConcurrencyLock::group.eq(group))
                .first()
                .await?
            else {
                return Ok(false);
            };

            acquired_or_replace(build, lock).await
        }
    }
}

async fn acquired_or_replace(build: &Build, lock: ConcurrencyLock) -> laravel::Result<bool> {
    if lock.build_id == build.id {
        return Ok(true);
    }

    let active = Build::find(lock.build_id).await?;

    let cutoff = laravel::now().minus(2.hours()).timestamp();

    let stale = active.as_ref().is_none_or(|active| {
        !matches!(active.status, BuildStatus::Queued | BuildStatus::Running) || active.updated_at < cutoff
    });

    if !stale {
        return Ok(false);
    }

    let mut lock = lock;

    update!(lock { build_id: build.id }).await?;

    Ok(true)
}

/// Releases a build's group when it finishes or is cancelled.
pub async fn release(build: &Build) {
    let Some(group) = &build.concurrency_group else {
        return;
    };

    ConcurrencyLock::query()
        .filter(
            ConcurrencyLock::repository_id.eq(build.repository_id)
                & ConcurrencyLock::group.eq(group)
                & ConcurrencyLock::build_id.eq(build.id),
        )
        .delete()
        .await
        .ok();
}

/// Starts the oldest queued run in the group, if one can acquire the lock.
pub async fn start_next(repository_id: u64, group: &str) -> laravel::Result<()> {
    let queued = Build::query()
        .filter(Build::repository_id.eq(repository_id) & Build::status.eq(BuildStatus::Queued))
        .order_by(Build::id.asc())
        .get()
        .await?;

    let Some(build) = queued
        .into_iter()
        .find(|build| build.concurrency_group.as_deref() == Some(group))
    else {
        return Ok(());
    };

    if try_acquire(&build).await? {
        crate::jobs::launch_build(&build).await?;
    }

    Ok(())
}

/// Releases a finished build's lock and asks the queue to start the next run.
pub async fn release_and_start_next(build: &Build) -> laravel::Result<()> {
    let Some(group) = &build.concurrency_group else {
        return Ok(());
    };

    release(build).await;

    StartNextRun {
        repository_id: build.repository_id,
        group: group.clone(),
    }
    .dispatch()
    .await?;

    Ok(())
}

/// Acquires the group and launches the build, or leaves it queued.
pub async fn start_if_free(build: &Build) -> laravel::Result<bool> {
    if !try_acquire(build).await? {
        return Ok(false);
    }

    crate::jobs::launch_build(build).await?;

    Ok(true)
}
