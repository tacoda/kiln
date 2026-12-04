use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The discussion is shared: a comment belongs to an issue, to a change
    // request, or to neither once both are optional.
    tx.schema()
        .alter("issue_comments", |table| {
            table
                .foreign_id("issue_id")
                .nullable()
                .change();
            table.foreign_id("pull_request_id").nullable();
        })
        .await?;

    tx.schema()
        .alter("pull_requests", |table| {
            table
                .foreign_id("issue_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
        })
        .await
}
