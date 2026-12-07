use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("change_request_approvals", |table| {
            table.id();
            table.foreign_id("change_request_id").constrained().cascade_on_delete();
            // The person who approved; the kiln attributes the decision.
            table.foreign_id("user_id").constrained().null_on_delete();
            table.timestamps();

            // One approval per person per change request.
            table.unique(["change_request_id", "user_id"]);
        })
        .await?;

    Ok(())
}
