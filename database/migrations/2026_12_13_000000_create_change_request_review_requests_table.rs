use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("change_request_review_requests", |table| {
            table.id();
            table.foreign_id("change_request_id").constrained().cascade_on_delete();
            // The named reviewer the change was sent to.
            table.foreign_id("reviewer_id").references("users").null_on_delete();
            // Who sent the request.
            table.foreign_id("requested_by_id").references("users").null_on_delete();
            // The tip at request time; a new tip makes the request stale.
            table.string("sha").nullable();
            table.timestamps();

            // One request per reviewer per change request; re-requesting
            // refreshes the same row.
            table.unique(["change_request_id", "reviewer_id"]);
        })
        .await?;

    Ok(())
}
