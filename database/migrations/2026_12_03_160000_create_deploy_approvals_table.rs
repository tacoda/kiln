use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("deploy_approvals", |table| {
            table.id();
            table.foreign_id("build_id").constrained().cascade_on_delete();
            table.string("job");
            // Null user and decision "pending" until a person decides.
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("decision").default("pending");
            table.timestamp("decided_at").nullable();
            table.timestamps();

            table.unique(["build_id", "job"]);
        })
        .await?;

    Ok(())
}
