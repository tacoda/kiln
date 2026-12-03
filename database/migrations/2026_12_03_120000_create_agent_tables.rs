use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("llm_provider").nullable();
            table.string("llm_base_url").nullable();
            table.text("llm_api_key").nullable();
            table.string("llm_model").nullable();
        })
        .await?;

    tx.schema()
        .create("agent_runs", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.big_integer("build_id").nullable().index();
            table.string("provider").length(32);
            table.string("model");
            table.text("prompt");
            table.string("status").length(16);
            table.long_text("result").nullable();
            table.timestamp("started_at").nullable();
            table.timestamp("finished_at").nullable();
            table.timestamps();

            table.index(["repository_id", "id"]);
        })
        .await?;

    tx.schema()
        .create("agent_session_lines", |table| {
            table.id();
            table.foreign_id("agent_run_id").constrained().cascade_on_delete();
            table.big_integer("sequence");
            table.string("role").length(16);
            table.long_text("content");
            table.timestamp("created_at");

            table.unique(["agent_run_id", "sequence"]);
        })
        .await
}
