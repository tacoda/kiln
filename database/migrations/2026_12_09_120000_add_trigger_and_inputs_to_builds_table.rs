use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("builds", |table| {
            // Why the firing started: a push, a change request, a schedule,
            // or a person's hand on a manual run.
            table.string("trigger").default("push");
            // The values a manual run carried, for the run's record.
            table.json("inputs").nullable();
        })
        .await?;

    Ok(())
}
