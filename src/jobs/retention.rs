/// The retention the house states: per repository, the last 100 runs keep
/// their logs in full; older runs keep their result but lose their log
/// bodies and working directories. Sessions and history events stay.
pub async fn prune_old_builds() -> laravel::Result<()> {
    const KEEP_RUNS: u64 = 100;

    let repositories = crate::models::Repository::query().get().await?;

    for repository in repositories {
        let keep_ids: Vec<u64> = crate::models::Build::query()
            .filter(crate::models::Build::repository_id.eq(repository.id))
            .order_by(crate::models::Build::id.desc())
            .limit(KEEP_RUNS)
            .pluck(crate::models::Build::id)
            .await?;

        let stale_ids: Vec<u64> = crate::models::Build::query()
            .filter(
                crate::models::Build::repository_id.eq(repository.id) & crate::models::Build::id.is_not_in(&keep_ids),
            )
            .pluck(crate::models::Build::id)
            .await?;

        if stale_ids.is_empty() {
            continue;
        }

        laravel::db::query!("UPDATE build_steps SET output = NULL WHERE build_id IN ({...stale_ids})")
            .statement()
            .await?;

        laravel::db::query!("DELETE FROM build_outputs WHERE build_id IN ({...stale_ids})")
            .statement()
            .await?;

        laravel::db::query!("DELETE FROM build_artifacts WHERE build_id IN ({...stale_ids})")
            .statement()
            .await?;

        for id in stale_ids {
            tokio::fs::remove_dir_all(crate::support::build_dir(id)).await.ok();
            crate::support::artifact_store::prune(id).await;
        }
    }

    Ok(())
}
