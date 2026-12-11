use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("build_outputs", |table| {
            table.id();
            table.foreign_id("build_id").constrained().cascade_on_delete();
            table.string("job");
            table.string("name");
            table.text("value");
            table.timestamps();

            table.unique(["build_id", "job", "name"]);
            table.index(["build_id", "job"]);
        })
        .await?;

    tx.schema()
        .create("build_artifacts", |table| {
            table.id();
            table.foreign_id("build_id").constrained().cascade_on_delete();
            table.string("job");
            table.string("path");
            table.big_integer("size");
            table.timestamps();

            table.unique(["build_id", "job", "path"]);
            table.index(["build_id", "job"]);
        })
        .await?;

    Ok(())
}
