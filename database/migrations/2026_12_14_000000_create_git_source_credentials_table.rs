use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("git_source_credentials", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("host");
            // The token column holds only ciphertext (K1/K4); the model wraps
            // it in Encrypted<String> so it is encrypted on write.
            table.text("token");
            table.timestamps();

            table.unique(["user_id", "host"]);
        })
        .await
}
