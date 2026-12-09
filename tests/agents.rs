use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{
    AgentRun, AgentSessionLine, AgentStatus, Build, BuildStatus, BuildStep, Issue, Repository, StepStatus, User,
};
use app::support;
use app::workflows::AgentSession;

fn anthropic_response(blocks: serde_json::Value) -> serde_json::Value {
    let wants_tool = blocks["content"]
        .as_array()
        .is_some_and(|content| content.iter().any(|block| block["type"] == "tool_use"));

    serde_json::json!({
        "id": "msg_1",
        "type": "message",
        "role": "assistant",
        "stop_reason": if wants_tool { "tool_use" } else { "end_turn" },
        "content": blocks["content"],
        "usage": { "input_tokens": 10, "output_tokens": 5 },
    })
}

fn tool_use(id: &str, name: &str, input: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "type": "tool_use", "id": id, "name": name, "input": input })
}

#[laravel::test]
async fn dispatching_requires_a_connected_provider(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "abc123def456".to_owned(),
        status: app::models::BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    app.post(format!("/builds/{}/agent-runs", build.id))
        .acting_as(&user)
        .json(serde_json::json!({ "prompt": "look around" }))
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn an_agent_reads_the_source_and_files_an_issue(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "abc123def456".to_owned(),
        status: app::models::BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    let mut user = user;
    update!(user {
        llm_api_key: "sk-test-key"
    })
    .await?;

    // Seed the fetched source the agent will read.
    tokio::fs::create_dir_all(support::build_dir(build.id)).await?;
    tokio::fs::write(support::build_dir(build.id) + "/README.md", "# kiln\n").await?;

    let agent_run = create!(AgentRun {
        user: &user,
        repository: &repository,
        build: &build,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "Look at the README and file an issue about it.".to_owned(),
        status: AgentStatus::Running,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let http = laravel::http::client::fake().with(
        "api.anthropic.com/*",
        laravel::http::client::sequence()
            .push(anthropic_response(serde_json::json!({ "content": [tool_use(
                    "tool_1",
                    "read_file",
                    serde_json::json!({ "path": "README.md" }),
                )] })))
            .push(anthropic_response(serde_json::json!({ "content": [
                    tool_use("tool_2", "file_issue", serde_json::json!({
                        "title": "README is thin",
                        "body": "The README only has a title.",
                    })),
                ] })))
            .push(anthropic_response(serde_json::json!({ "content": [
                    { "type": "text", "text": "Filed the issue." },
                ] }))),
    );

    let run = app
        .workflow(AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    let agent_run = AgentRun::find_or_fail(agent_run.id).await?;

    assert_eq!(agent_run.status, AgentStatus::Succeeded);
    assert_eq!(agent_run.result.as_deref(), Some("Filed the issue."));

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(issue.title, "README is thin");
    assert!(issue.body.as_deref().unwrap().contains("Filed by an agent"));

    // Two assistant exchanges plus two tool-result messages, in order.
    assert_eq!(
        AgentSessionLine::query()
            .filter(AgentSessionLine::agent_run_id.eq(agent_run.id))
            .count()
            .await?,
        5
    );

    // Every exchange's tokens land on the run: three responses, 10 in and 5
    // out each.
    assert_eq!(agent_run.input_tokens, 30);
    assert_eq!(agent_run.output_tokens, 15);

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn the_sessions_page_lists_the_sessions_the_viewer_can_read(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let owner = user;

    let _session = create!(AgentRun {
        user: &owner,
        repository: &repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "review the diff".to_owned(),
        status: AgentStatus::Succeeded,
        input_tokens: 30,
        output_tokens: 15,
    })
    .await?;

    // A stranger's session in their own repository stays invisible.
    let stranger = create!(User {
        name: "Mallory",
        email: "mallory@example.com",
        password: "password",
    })
    .await?;

    let strangers_repository = create!(Repository {
        user: &stranger,
        name: "quiet-repo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let _hidden = create!(AgentRun {
        user: &stranger,
        repository: &strangers_repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "nobody should read this".to_owned(),
        status: AgentStatus::Running,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    app.get("/sessions")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("review the diff")
        .assert_see(r#""input_tokens":30"#)
        .assert_dont_see("nobody should read this");

    // The status filter narrows the list.
    app.get("/sessions?status=running")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see("review the diff");

    Ok(())
}

#[laravel::test]
async fn enabled_skills_are_injected_into_the_agent_context(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    // Install a skill for the dispatching user.
    let source = format!(
        "{}/review",
        support::worktree_dir(0).replace("worktrees/0", "test-skill-src")
    );
    tokio::fs::create_dir_all(&source).await?;
    tokio::fs::write(
        format!("{source}/SKILL.md"),
        "# Review skill\nAlways check the tests.\n",
    )
    .await?;

    let mut user = user;
    update!(user {
        llm_api_key: "sk-test-key",
        agent_config: Some(laravel::db::Json(app::support::AgentConfig {
            tools: vec!["list_files".to_owned()],
            mcp_servers: Vec::new(),
            skills: vec![app::support::AgentSkill {
                name: "review".to_owned(),
                source: source.clone(),
                enabled: true,
            }],
            plugins: Vec::new(),
        })),
    })
    .await?;

    app::actions::install_agent_skill(&user, "review", &source).await?;

    let agent_run = create!(AgentRun {
        user: &user,
        repository: &repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "look around".to_owned(),
        status: AgentStatus::Running,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let http = laravel::http::client::fake().with(
        "api.anthropic.com/*",
        laravel::http::client::sequence().push(anthropic_response(serde_json::json!({
            "content": [{ "type": "text", "text": "Done." }],
        }))),
    );

    let run = app
        .workflow(AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    // The skill's SKILL.md was part of the system prompt sent to the model.
    http.assert_sent(|request| {
        request.url().contains("api.anthropic.com")
            && request.data()["system"]
                .as_str()
                .is_some_and(|system| system.contains("Always check the tests."))
    });

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn an_agent_plugin_shapes_the_agents_context_and_tools(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    // An agent plugin package: instructions plus an MCP server it brings.
    let source = "storage/app/test-plugin-src/deploy-kit";
    tokio::fs::create_dir_all(source).await?;
    tokio::fs::write(
        format!("{source}/kiln.agent-plugin.json"),
        r#"{
            "name": "deploy-kit",
            "version": "0.3.0",
            "instructions": "INSTRUCTIONS.md",
            "mcp_servers": [{ "name": "deploy", "url": "https://deploy.example.com/mcp" }]
        }"#,
    )
    .await?;
    tokio::fs::write(format!("{source}/INSTRUCTIONS.md"), "Deploy on Fridays only.\n").await?;

    let mut user = user;
    update!(user {
        llm_api_key: "sk-test-key"
    })
    .await?;

    app::actions::install_agent_plugin(&user, source).await?;

    let agent_run = create!(AgentRun {
        user: &user,
        repository: &repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "ship it".to_owned(),
        status: AgentStatus::Running,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let http = laravel::http::client::fake()
        .with(
            "deploy.example.com/*",
            laravel::http::client::sequence()
                .push(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": { "protocolVersion": "2025-03-26", "capabilities": {}, "serverInfo": { "name": "deploy" }, "sessionId": "sess-9" },
                }))
                .push(serde_json::json!({ "jsonrpc": "2.0", "id": 1, "result": {} }))
                .push(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": { "tools": [{
                        "name": "ship",
                        "description": "Ship a release.",
                        "inputSchema": { "type": "object", "properties": {} },
                    }] },
                })),
        )
        .with(
            "api.anthropic.com/*",
            laravel::http::client::sequence().push(anthropic_response(serde_json::json!({
                "content": [{ "type": "text", "text": "Standing by." }],
            }))),
        );

    let run = app
        .workflow(AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    // The plugin's instructions reached the model's system prompt, and the
    // plugin's MCP server was listed so its tools were offered.
    http.assert_sent(|request| {
        request.url().contains("api.anthropic.com")
            && request.data()["system"]
                .as_str()
                .is_some_and(|system| system.contains("Deploy on Fridays only."))
    });
    http.assert_sent(|request| {
        request.url().contains("api.anthropic.com")
            && request.data()["tools"]
                .as_array()
                .is_some_and(|tools| tools.iter().any(|tool| tool["name"] == "mcp__deploy__ship"))
    });
    http.assert_sent(|request| {
        request.url().contains("deploy.example.com") && request.data()["method"] == "tools/list"
    });

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn the_search_reaches_the_logs_the_viewer_can_read(app: Application) -> laravel::Result<()> {
    use app::models::AgentStatus;

    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let agent_run = create!(AgentRun {
        user: &user,
        repository: &repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "look at the models".to_owned(),
        status: AgentStatus::Succeeded,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    create!(AgentSessionLine {
        agent_run: &agent_run,
        sequence: 1,
        role: "assistant".to_owned(),
        content: "the change touches src/models/repository.rs and its policy".to_owned(),
    })
    .await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "abc123def456".to_owned(),
        status: BuildStatus::Failed,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    create!(BuildStep {
        build: &build,
        name: "cargo test".to_owned(),
        status: StepStatus::Failed,
        output: Some("panicked at models::build::assert_status: the policy refused".to_owned()),
    })
    .await?;

    app.get("/search?q=src/models")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("repository.rs and its policy")
        .assert_dont_see("panicked at models::build");

    app.get("/search?q=panicked")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("the policy refused")
        .assert_dont_see("repository.rs and its policy");

    // A stranger's eyes reach neither log.
    let stranger = create!(User {
        name: "Mallory",
        email: "mallory@example.com",
        password: "password",
    })
    .await?;

    app.get("/search?q=panicked")
        .acting_as(&stranger)
        .await
        .assert_ok()
        .assert_dont_see("the policy refused");

    Ok(())
}
