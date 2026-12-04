use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The product language is "change request"; the table follows.
    tx.schema().rename("pull_requests", "change_requests").await?;

    tx.schema()
        .alter("issue_comments", |table| {
            table.rename_column("pull_request_id", "change_request_id");
        })
        .await?;

    // An agent run may be dispatched onto a change request, working in its
    // worktree — the handoff point between a user and an agent.
    tx.schema()
        .alter("agent_runs", |table| {
            table
                .foreign_id("change_request_id")
                .nullable()
                .references("change_requests")
                .null_on_delete();
        })
        .await?;

    Ok(())
}
