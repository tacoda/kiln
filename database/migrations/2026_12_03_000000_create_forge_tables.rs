use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password").nullable();
            table.remember_token();
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await?;

    tx.schema()
        .create("repositories", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.json("commands").default("[]");
            table.timestamps();

            table.unique(["user_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("memberships", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role");
            table.timestamps();

            table.unique(["repository_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("issues", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("number");
            table.string("title");
            table.long_text("body").nullable();
            table.string("state").length(16);
            table.timestamps();

            table.unique(["repository_id", "number"]);
        })
        .await?;

    tx.schema()
        .create("issue_comments", |table| {
            table.id();
            table.foreign_id("issue_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.long_text("body");
            table.timestamps();

            table.index(["issue_id", "id"]);
        })
        .await?;

    tx.schema()
        .create("pull_requests", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("number");
            table.string("title");
            table.long_text("body").nullable();
            table.string("head_branch");
            table.string("base_branch");
            table.string("state").length(16);
            table.string("merge_commit_sha").length(40).nullable();
            table.timestamp("merged_at").nullable();
            table.timestamps();

            table.unique(["repository_id", "number"]);
        })
        .await?;

    tx.schema()
        .create("builds", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("branch");
            table.string("sha").length(40);
            table.string("status").length(16);
            table.uuid("run_id").nullable();
            table.timestamp("started_at").nullable();
            table.timestamp("finished_at").nullable();
            table.timestamps();

            table.index(["repository_id", "id"]);
        })
        .await?;

    tx.schema()
        .create("build_steps", |table| {
            table.id();
            table.foreign_id("build_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("status").length(16);
            table.long_text("output").nullable();
            table.timestamp("started_at").nullable();
            table.timestamp("finished_at").nullable();
            table.timestamps();

            table.index(["build_id", "id"]);
        })
        .await?;

    tx.schema()
        .create("mirrors", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("forge").length(16);
            table.string("remote");
            table.text("token");
            table.boolean("enabled").default(true);
            table.timestamp("last_synced_at").nullable();
            table.timestamps();

            table.unique("repository_id");
        })
        .await
}
