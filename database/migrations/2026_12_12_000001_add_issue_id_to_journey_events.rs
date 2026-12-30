use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("journey_events", |table| {
            table.foreign_id("issue_id").nullable().constrained().null_on_delete();
        })
        .await?;

    Ok(())
}
