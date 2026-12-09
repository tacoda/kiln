use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("diff_comments", |table| {
            table.id();
            table.foreign_id("change_request_id").constrained().cascade_on_delete();
            // The person who left the note; the kiln attributes it.
            table.foreign_id("user_id").constrained().null_on_delete();
            // The file and the line on the new side the note anchors to.
            table.string("path");
            table.integer("line");
            table.text("body");
            table.timestamps();

            table.index(["change_request_id", "path", "line"]);
        })
        .await?;

    Ok(())
}
