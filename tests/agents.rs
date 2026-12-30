use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{
    AgentRun, AgentSessionLine, AgentStatus, Build, BuildStatus, BuildStep, Issue, Repository, StepStatus, User,
};
use app::support;
use app::workflows::definition;
use app::workflows::{AgentSession, BuildPipeline};

mod common;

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
        archived: false,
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
        archived: false,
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
        file: false,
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
        archived: false,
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
        file: false,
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
        archived: false,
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
        file: false,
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
        archived: false,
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
        file: false,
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
        archived: false,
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
        file: false,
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
        archived: false,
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
        file: false,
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

#[laravel::test]
async fn a_duty_agent_files_its_work_as_a_change_request(app: Application) -> laravel::Result<()> {
    let (repository, sha) = common::seed_repository("Ada", "kiln-demo").await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: app::models::BuildStatus::Succeeded,
        trigger: "manual".to_owned(),
        inputs: None,
    })
    .await?;

    let mut owner = repository.user().first_or_fail().await?;

    update!(owner {
        llm_api_key: "sk-test-key"
    })
    .await?;

    // The workflow hands the sweep to an agent that files its work.
    let workflow = definition::parse(
        ".kiln/workflows/nightly.toml",
        r#"name = "nightly"
on = "manual"

[jobs.sweep]
steps = [{ uses = "kiln/agent", with = { prompt = "bump the version stamp", file = true } }]
"#,
    )
    .unwrap();

    let jobs = workflow.into_job_plans(true).unwrap();

    // The agent step runs inline, so the LLM responses are ready before the
    // pipeline starts.
    let http = laravel::http::client::fake().with(
        "api.anthropic.com/*",
        laravel::http::client::sequence()
            .push(anthropic_response(serde_json::json!({ "content": [tool_use(
                    "tool_1",
                    "run_command",
                    serde_json::json!({ "command": "echo stamped > VERSION" }),
                )] })))
            .push(anthropic_response(serde_json::json!({ "content": [
                    { "type": "text", "text": "Stamped the version." },
                ] }))),
    );

    let run = app
        .workflow(BuildPipeline {
            build_id: build.id,
            commands: Vec::new(),
            jobs,
            runner_limit: 4,
            verbose_logs: true,
            inputs: None,
        })
        .await;

    run.assert_completed();

    let agent_run = AgentRun::query()
        .filter(AgentRun::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    assert!(agent_run.file);
    let change_request_id = agent_run.change_request_id.expect("the run filed a change request");

    // The run filed a change request for the agent's work.
    let change_request = app::models::ChangeRequest::find_or_fail(change_request_id).await?;

    assert!(change_request.title.starts_with("duty: "));
    assert_eq!(change_request.state, app::models::ChangeRequestState::Open);

    // The session's work committed and checks fired on the new tip.
    let firings = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .count()
        .await?;

    assert!(firings >= 1, "the filed work fires its checks");

    let content = support::read_worktree_file(&change_request, "VERSION").await?;

    assert_eq!(content, "stamped\n");

    // The history ties the agent's work to the request.
    let journey = app::models::JourneyEvent::query()
        .filter(app::models::JourneyEvent::change_request_id.eq(change_request.id))
        .get()
        .await?;

    assert!(
        journey.iter().any(|event| event.kind == "change_request.agent_filed"),
        "the filing is on the record: {:?}",
        journey.iter().map(|event| &event.kind).collect::<Vec<_>>()
    );

    let _ = http;

    Ok(())
}

#[laravel::test]
async fn a_failed_agent_step_fails_its_build(app: Application) -> laravel::Result<()> {
    let (repository, sha) = common::seed_repository("Ada", "kiln-demo").await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: app::models::BuildStatus::Succeeded,
        trigger: "manual".to_owned(),
        inputs: None,
    })
    .await?;

    let mut owner = repository.user().first_or_fail().await?;

    update!(owner {
        llm_api_key: "sk-test-key"
    })
    .await?;

    let workflow = definition::parse(
        ".kiln/workflows/sweep.toml",
        r#"name = "sweep"
on = "manual"

[jobs.sweep]
steps = [{ uses = "kiln/agent", with = { prompt = "look around" }, required = true }]
"#,
    )
    .unwrap();

    let jobs = workflow.into_job_plans(true).unwrap();

    // The agent never answers: every turn asks for another tool call, so it
    // hits the exchange limit.
    let mut sequence = laravel::http::client::sequence();

    for turn in 0..39 {
        sequence = sequence.push(anthropic_response(serde_json::json!({
            "content": [tool_use(&format!("tool_{turn}"), "list_files", serde_json::json!({}))],
        })));
    }

    let _http = laravel::http::client::fake().with("api.anthropic.com/*", sequence);

    let run = app
        .workflow(BuildPipeline {
            build_id: build.id,
            commands: Vec::new(),
            jobs,
            runner_limit: 4,
            verbose_logs: true,
            inputs: None,
        })
        .await;

    // The job step retries twice with backoff before the run fails for good.
    app.travel(2.minutes());
    run.advance().await;
    app.travel(2.minutes());
    run.advance().await;
    run.assert_failed();

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Failed);

    let step = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq("sweep / kiln/agent"))
        .first_or_fail()
        .await?;

    assert_eq!(step.status, StepStatus::Failed);
    assert!(
        step.output.unwrap_or_default().contains("exchange limit"),
        "the failure reason reaches the step"
    );

    Ok(())
}

/// Builds an agent config with one MCP server carrying encrypted auth.
fn mcp_server_with_auth() -> laravel::Result<app::support::McpServer> {
    Ok(app::support::McpServer {
        name: "deploy".to_owned(),
        url: "https://deploy.example.com/mcp".to_owned(),
        enabled: true,
        auth: Some(app::support::McpAuth {
            bearer_token: Some(laravel::crypt::encrypt_string("sk-mcp-bearer-token")?),
            headers: vec![app::support::McpHeader {
                name: "X-Api-Key".to_owned(),
                value: laravel::crypt::encrypt_string("abc-123-secret")?,
            }],
        }),
    })
}

#[laravel::test]
async fn mcp_calls_send_the_configured_auth_headers(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let mut user = user;
    update!(user {
        llm_api_key: "sk-test-key",
        agent_config: Some(laravel::db::Json(app::support::AgentConfig {
            tools: Vec::new(),
            mcp_servers: vec![mcp_server_with_auth()?],
            skills: Vec::new(),
            plugins: Vec::new(),
        })),
    })
    .await?;

    let agent_run = create!(AgentRun {
        user: &user,
        repository: &repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "ship it".to_owned(),
        status: AgentStatus::Running,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let mcp_jsonrpc = |result: serde_json::Value| serde_json::json!({ "jsonrpc": "2.0", "id": 1, "result": result });

    let http = laravel::http::client::fake()
        .with(
            "deploy.example.com/*",
            laravel::http::client::sequence()
                // list_tools: initialize, notifications/initialized, tools/list.
                .push(mcp_jsonrpc(serde_json::json!({
                    "protocolVersion": "2025-03-26", "capabilities": {}, "serverInfo": { "name": "deploy" }, "sessionId": "s1",
                })))
                .push(mcp_jsonrpc(serde_json::json!({})))
                .push(mcp_jsonrpc(serde_json::json!({
                    "tools": [{ "name": "ship", "description": "Ship a release.", "inputSchema": { "type": "object", "properties": {} } }],
                })))
                // call_tool: initialize, notifications/initialized, tools/call.
                .push(mcp_jsonrpc(serde_json::json!({
                    "protocolVersion": "2025-03-26", "capabilities": {}, "serverInfo": { "name": "deploy" }, "sessionId": "s2",
                })))
                .push(mcp_jsonrpc(serde_json::json!({})))
                .push(mcp_jsonrpc(serde_json::json!({
                    "content": [{ "type": "text", "text": "shipped" }], "isError": false,
                }))),
        )
        .with(
            "api.anthropic.com/*",
            laravel::http::client::sequence()
                .push(anthropic_response(serde_json::json!({ "content": [tool_use(
                    "tool_1",
                    "mcp__deploy__ship",
                    serde_json::json!({}),
                )] })))
                .push(anthropic_response(serde_json::json!({ "content": [
                    { "type": "text", "text": "Shipped." },
                ] }))),
        );

    let run = app
        .workflow(AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    // Every MCP call carried the configured bearer token and custom header.
    http.assert_sent(|request| {
        request.url().contains("deploy.example.com")
            && request.has_header("authorization", "Bearer sk-mcp-bearer-token")
            && request.has_header("X-Api-Key", "abc-123-secret")
            && request.data()["method"] == "tools/call"
    });
    http.assert_sent(|request| {
        request.url().contains("deploy.example.com")
            && request.has_header("authorization", "Bearer sk-mcp-bearer-token")
            && request.data()["method"] == "tools/list"
    });

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn a_local_mock_mcp_server_receives_the_configured_auth_headers(app: Application) -> laravel::Result<()> {
    use app::support::{McpAuth, McpHeader, McpServer};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let _ = &app;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;

    let server = McpServer {
        name: "local".to_owned(),
        url: format!("http://{addr}/mcp"),
        enabled: true,
        auth: Some(McpAuth {
            bearer_token: Some(laravel::crypt::encrypt_string("sk-local-bearer")?),
            headers: vec![McpHeader {
                name: "x-team".to_owned(),
                value: laravel::crypt::encrypt_string("team-value")?,
            }],
        }),
    };

    // A real local HTTP server: it records the request headers of every call
    // and answers the JSON-RPC handshake.
    let mock = tokio::spawn(async move {
        let mut seen = Vec::new();

        // list_tools issues initialize, notifications/initialized, tools/list.
        for _ in 0..3 {
            let (mut socket, _) = listener.accept().await?;
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];

            // Read until the end of the request headers, then until the
            // body's content-length is fully buffered.
            let headers_end = loop {
                let n = socket.read(&mut chunk).await?;
                if n == 0 {
                    break None;
                }
                buf.extend_from_slice(&chunk[..n]);
                if let Some(position) = buf.windows(4).position(|window| window == b"\r\n\r\n") {
                    break Some(position + 4);
                }
            };

            let Some(headers_end) = headers_end else { break };

            let headers = String::from_utf8_lossy(&buf[..headers_end]).to_string();
            let content_length = headers
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .and_then(|value| value.trim().parse::<usize>().ok())
                })
                .unwrap_or(0);

            while buf.len() < headers_end + content_length {
                let n = socket.read(&mut chunk).await?;
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
            }

            let text = String::from_utf8_lossy(&buf).to_string();

            let body = if text.contains("\"tools/list\"") {
                r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"ping","description":"Ping","inputSchema":{"type":"object"}}]}}"#
            } else if text.contains("\"initialize\"") {
                r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-03-26","capabilities":{},"serverInfo":{"name":"mock"},"sessionId":"s1"}}"#
            } else {
                r#"{"jsonrpc":"2.0","id":1,"result":{}}"#
            };

            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );

            socket.write_all(response.as_bytes()).await?;

            seen.push(text);
        }

        Ok::<_, std::io::Error>(seen)
    });

    let tools = app::services::mcp::list_tools(&server).await?;

    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "ping");

    let seen = mock.await??;

    assert_eq!(seen.len(), 3, "the handshake made three calls: {seen:?}");
    assert!(
        seen.iter().all(|headers| headers
            .to_ascii_lowercase()
            .contains("authorization: bearer sk-local-bearer")),
        "every call sent the bearer token: {seen:?}"
    );
    assert!(
        seen.iter()
            .all(|headers| headers.to_ascii_lowercase().contains("x-team: team-value")),
        "every call sent the custom header: {seen:?}"
    );

    Ok(())
}

#[laravel::test]
async fn an_mcp_auth_error_surfaces_as_a_tool_result_without_leaking_the_token(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let mut user = user;
    update!(user {
        llm_api_key: "sk-test-key",
        agent_config: Some(laravel::db::Json(app::support::AgentConfig {
            tools: Vec::new(),
            mcp_servers: vec![mcp_server_with_auth()?],
            skills: Vec::new(),
            plugins: Vec::new(),
        })),
    })
    .await?;

    let agent_run = create!(AgentRun {
        user: &user,
        repository: &repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "ship it".to_owned(),
        status: AgentStatus::Running,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    // The MCP server rejects every call with 401.
    let http = laravel::http::client::fake().with("deploy.example.com/*", 401).with(
        "api.anthropic.com/*",
        laravel::http::client::sequence()
            .push(anthropic_response(serde_json::json!({ "content": [tool_use(
                    "tool_1",
                    "mcp__deploy__ship",
                    serde_json::json!({}),
                )] })))
            .push(anthropic_response(serde_json::json!({ "content": [
                    { "type": "text", "text": "The deploy call was refused." },
                ] }))),
    );

    let run = app
        .workflow(AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    // The auth failure became a tool result on the session record, and the
    // bearer token appears nowhere in it.
    let lines = AgentSessionLine::query()
        .filter(AgentSessionLine::agent_run_id.eq(agent_run.id))
        .order_by(AgentSessionLine::sequence.asc())
        .get()
        .await?;

    let tool_lines = lines
        .iter()
        .filter(|line| line.role == "tool")
        .map(|line| line.content.clone())
        .collect::<Vec<_>>()
        .join("\n");

    assert!(tool_lines.contains("the MCP call failed"), "{tool_lines}");
    assert!(
        !tool_lines.contains("sk-mcp-bearer-token"),
        "token leaked: {tool_lines}"
    );
    assert!(
        !tool_lines.contains("abc-123-secret"),
        "header value leaked: {tool_lines}"
    );

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn a_failed_provider_call_is_recorded_without_the_api_key(app: Application) -> laravel::Result<()> {
    // The redaction helper itself.
    assert_eq!(
        app::services::llm::redact("boom with sk-abc inside", "sk-abc"),
        "boom with [redacted] inside"
    );

    let user = create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let mut user = user;
    update!(user {
        llm_api_key: "sk-e2e-secret-key"
    })
    .await?;

    let agent_run = create!(AgentRun {
        user: &user,
        repository: &repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "look around".to_owned(),
        status: AgentStatus::Running,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let http = laravel::http::client::fake().with("api.anthropic.com/*", 401);

    let run = app
        .workflow(AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    // The session step retries with backoff before the run fails for good.
    app.travel(2.minutes());
    run.advance().await;
    app.travel(2.minutes());
    run.advance().await;
    run.assert_failed();

    let agent_run = AgentRun::find_or_fail(agent_run.id).await?;

    assert_eq!(agent_run.status, AgentStatus::Failed);

    let result = agent_run.result.unwrap_or_default();
    assert!(!result.is_empty());
    assert!(
        !result.contains("sk-e2e-secret-key"),
        "key leaked into the session result: {result}"
    );

    let _ = http;
    Ok(())
}
