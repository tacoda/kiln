use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            // The instance-admin flag; the backfill below promotes the oldest
            // existing account, and registration bootstraps the first user.
            table.boolean("is_admin").default(false);
            // Null means the account is active; a timestamp marks it disabled.
            table.timestamp("disabled_at").nullable();
        })
        .await?;

    // Singleton row holding the instance registration policy (D1/D5): open
    // registration with no domain allowlist until an admin edits it.
    tx.schema()
        .create("instance_settings", |table| {
            table.id();
            table.string("registration_mode").default("open");
            table.json("allowed_domains").default("[]");
            table.timestamps();
        })
        .await?;

    // Single-use invite links; only the SHA-256 of the token is stored (D6).
    tx.schema()
        .create("invites", |table| {
            table.id();
            table.string("token_hash").unique();
            table.string("email").nullable();
            table.timestamp("expires_at");
            table.timestamp("used_at").nullable();
            table
                .foreign_id("used_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("revoked_at").nullable();
            table.foreign_id("created_by").references("users").cascade_on_delete();
            table.timestamps();
        })
        .await?;

    // Instance-level audit trail; journey_events stays repo-scoped (D7).
    tx.schema()
        .create("audit_events", |table| {
            table.id();
            table.foreign_id("actor_id").references("users").cascade_on_delete();
            table.string("action");
            table
                .foreign_id("target_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.text("summary");
            table.timestamp("created_at");

            table.index(["actor_id", "id"]);
        })
        .await?;

    // Upgrading an existing instance makes the oldest account (lowest id) the
    // sole instance admin.
    tx.query("UPDATE users SET is_admin = TRUE WHERE id = (SELECT MIN(id) FROM users)")
        .statement()
        .await?;

    tx.query("INSERT INTO instance_settings (registration_mode, allowed_domains, created_at, updated_at) VALUES ('open', '[]', NOW(), NOW())")
        .statement()
        .await?;

    Ok(())
}
