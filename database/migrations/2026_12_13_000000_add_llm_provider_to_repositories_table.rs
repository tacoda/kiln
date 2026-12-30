use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("repositories", |table| {
            table.string("llm_provider").nullable();
            table.string("llm_base_url").nullable();
            table.text("llm_api_key").nullable();
            table.string("llm_model").nullable();
        })
        .await?;

    Ok(())
}
