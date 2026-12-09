use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The membership role a gate expects from its decider: null keeps the
    // deploy gates' write rule, a kiln/person step names its own.
    tx.schema()
        .alter("deploy_approvals", |table| {
            table.string("role").nullable();
        })
        .await?;

    Ok(())
}
