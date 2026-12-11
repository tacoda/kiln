use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("change_request_approvals", |table| {
            // The exact commit the approver read. A new tip makes it stale.
            table.string("sha").nullable();
        })
        .await?;

    Ok(())
}
