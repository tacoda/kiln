use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("change_request_approvals", |table| {
            // One row per person per commit: a new tip is a new decision, and
            // re-deciding at the same tip replaces the previous row.
            table.drop_unique(["change_request_id", "user_id"]);

            // What the reviewer decided at that commit: approved, or changes
            // requested. Existing rows are approvals.
            table.string("decision").default("approved");
            // The note a request for changes requires.
            table.text("note").nullable();

            table.unique(["change_request_id", "user_id", "sha"]);
        })
        .await?;

    Ok(())
}
