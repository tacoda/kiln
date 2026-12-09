use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("agent_runs", |table| {
            // What the session spent, summed over its exchanges.
            table.integer("input_tokens").default(0);
            table.integer("output_tokens").default(0);
        })
        .await?;

    Ok(())
}
