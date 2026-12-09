use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The log house's index: agent transcripts and step logs answer a
    // substring question — code identifiers don't stem, so trigrams, not
    // word tokens.
    tx.query("CREATE EXTENSION IF NOT EXISTS pg_trgm").statement().await?;

    tx.query("CREATE INDEX agent_session_lines_trgm ON agent_session_lines USING gin(content gin_trgm_ops)")
        .statement()
        .await?;

    tx.query("CREATE INDEX build_steps_trgm ON build_steps USING gin(output gin_trgm_ops)")
        .statement()
        .await?;

    Ok(())
}
