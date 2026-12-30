use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("worktree_presences", |table| {
            table.id();
            table.foreign_id("change_request_id").constrained().cascade_on_delete();
            // One row per viewer per change request; the heartbeat refreshes it.
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // The last heartbeat; a viewer expires a fixed TTL after it.
            table.timestamp("last_seen_at");
            table.timestamps();

            table.unique(["change_request_id", "user_id"]);
        })
        .await?;

    Ok(())
}
