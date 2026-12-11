use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("builds", |table| {
            // A workflow can serialize its runs by naming a group.
            table.string("concurrency_group").nullable();
        })
        .await?;

    tx.schema()
        .create("concurrency_locks", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("group");
            table.foreign_id("build_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["repository_id", "group"]);
        })
        .await?;

    Ok(())
}
