use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_pauses", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            // One row per paused workflow file, keyed by path. The row is
            // deliberately not removed when the file is deleted: a stale row
            // is harmless (it only gates a path that no longer exists), and
            // re-adding the same path finds its pause state again.
            table.string("path");
            table.timestamp("paused_at");
            table
                .foreign_id("paused_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.unique(["repository_id", "path"]);
        })
        .await?;

    Ok(())
}
