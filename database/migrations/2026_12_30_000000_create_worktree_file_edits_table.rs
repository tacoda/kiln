use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("worktree_file_edits", |table| {
            table.id();
            table.foreign_id("change_request_id").constrained().cascade_on_delete();
            // One row per worktree path: the latest writer replaces the row.
            table.string("path");
            // Who wrote it: the signed-in person, or the agent/console identity.
            table.string("writer_name");
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            // The content version after the write; null when the file was deleted.
            table.string("version").nullable();
            table.timestamps();

            table.unique(["change_request_id", "path"]);
        })
        .await?;

    Ok(())
}
