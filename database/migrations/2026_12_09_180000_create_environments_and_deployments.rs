use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("environments", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("name");
            // The variables a deploy against this target receives, one
            // encrypted JSON object: secrets never enter the workflow file.
            table.text("variables");
            table.timestamps();

            table.unique(["repository_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("deployments", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.foreign_id("build_id").constrained().cascade_on_delete();
            // The person whose approval put it there.
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("environment");
            table.string("sha");
            table.timestamps();

            table.index(["repository_id", "environment"]);
        })
        .await?;

    Ok(())
}
