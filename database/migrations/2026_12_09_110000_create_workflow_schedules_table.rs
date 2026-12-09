use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_schedules", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            // One row per scheduled workflow file; the cron itself is read
            // fresh from the file, this row only remembers the last firing.
            table.string("path");
            table.timestamp("last_fired_at").nullable();
            table.timestamps();

            table.unique(["repository_id", "path"]);
        })
        .await?;

    Ok(())
}
