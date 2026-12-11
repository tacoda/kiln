use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("builds", |table| {
            // One run belongs to one workflow file; legacy command runs and
            // configuration checks leave both empty.
            table.string("workflow_path").nullable();
            table.string("workflow_name").nullable();
        })
        .await?;

    Ok(())
}
