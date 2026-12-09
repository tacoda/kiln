use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The console's logs join the log house's index.
    tx.query("CREATE INDEX console_runs_trgm ON console_runs USING gin(output gin_trgm_ops)")
        .statement()
        .await?;

    Ok(())
}
