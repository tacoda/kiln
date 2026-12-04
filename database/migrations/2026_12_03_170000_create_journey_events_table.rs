use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("journey_events", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.foreign_id("change_request_id").nullable().constrained().null_on_delete();
            table.foreign_id("build_id").nullable().constrained().null_on_delete();
            table.foreign_id("agent_run_id").nullable().constrained().null_on_delete();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("kind");
            table.text("summary");
            table.timestamp("created_at");

            table.index(["repository_id", "id"]);
        })
        .await?;

    Ok(())
}
