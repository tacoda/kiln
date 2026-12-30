use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("repositories", |table| {
            table.boolean("archived").default(false);
        })
        .await?;

    tx.schema()
        .alter("mirrors", |table| {
            table.text("last_error").nullable();
        })
        .await
}
