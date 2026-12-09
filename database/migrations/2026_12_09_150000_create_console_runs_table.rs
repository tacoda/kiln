use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("console_runs", |table| {
            table.id();
            table.foreign_id("change_request_id").constrained().cascade_on_delete();
            // The person who ran the command; the kiln attributes the log.
            table.foreign_id("user_id").constrained().null_on_delete();
            table.string("command");
            // The full output while the run is young; retention compacts it
            // the same way firing logs go.
            table.text("output").nullable();
            table.string("status").default("running");
            table.timestamps();
        })
        .await?;

    Ok(())
}
