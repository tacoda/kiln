use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, ChangeRequest, ChangeRequestState, Issue};
use app::support;

mod common;

#[laravel::test]
async fn creating_a_change_request_cuts_a_branch_from_the_base_branch(app: Application) -> laravel::Result<()> {
    let (repository, base_sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(change_request.number, 1);
    assert_eq!(change_request.head_branch, "change/1");
    assert_eq!(change_request.base_branch, "main");
    assert_eq!(change_request.state, ChangeRequestState::Open);

    // The branch exists and points at the base branch as it was when cut.
    assert_eq!(support::head_sha(repository.id, "change/1").await?, Some(base_sha));

    // A worktree is attached for commits (human or agent).
    assert!(
        tokio::fs::metadata(support::worktree_dir(change_request.id))
            .await
            .is_ok()
    );

    Ok(())
}

#[laravel::test]
async fn a_passing_firing_lets_a_change_request_land_and_keeps_the_head_branch(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // The author pushes commits onto the change branch, which fires a build.
    let work = common::work_dir(repository.id);
    let _ = &work;

    let tip = push_commit_onto_change_branch(&repository, &change_request).await?;

    create!(Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip.clone(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;

    assert_eq!(change_request.state, ChangeRequestState::Merged);
    assert_eq!(change_request.merge_commit_sha.as_deref(), Some(tip.as_str()));
    assert!(change_request.merged_at.is_some());

    // The base branch fast-forwarded onto the exact commit that passed; the
    // head branch is kept (only the worktree is removed), so it stays visible
    // with a link to the merged request.
    assert_eq!(support::head_sha(repository.id, "main").await?, Some(tip.clone()));
    assert_eq!(support::head_sha(repository.id, "change/1").await?, Some(tip.clone()));
    assert!(
        tokio::fs::metadata(support::worktree_dir(change_request.id))
            .await
            .is_err()
    );

    // The landing cites what the plan showed: the files this change touches.
    let app::models::JourneyEvent { summary, .. } =
        app::models::JourneyEvent::first_where(app::models::JourneyEvent::kind.eq("change_request.landed"))
            .await?
            .unwrap();

    assert!(summary.contains("the plan showed CHANGELOG.md"), "{summary}");

    Ok(())
}

#[laravel::test]
async fn a_landing_is_refused_when_the_base_moved(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "May be stale")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    let tip = push_commit_onto_change_branch(&repository, &change_request).await?;

    // The change branch fires and passes...
    create!(Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip.clone(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    // ...but the base branch moves before the landing.
    let _ = push_commit_onto_main(&repository).await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    // Nothing changed: the base branch stayed put and the request stayed open.
    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, ChangeRequestState::Open);

    Ok(())
}

#[laravel::test]
async fn a_landing_is_refused_without_a_passing_firing(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "No firing yet")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    Ok(())
}

async fn push_commit_onto_change_branch(
    repository: &app::models::Repository,
    change_request: &app::models::ChangeRequest,
) -> laravel::Result<String> {
    use laravel::process::Process;

    // The author commits into the worktree kiln attached at creation; the
    // branch tip moves without a push.
    let worktree = support::worktree_dir(change_request.id);

    tokio::fs::write(format!("{worktree}/CHANGELOG.md"), "changed\n").await?;

    Process::new(["git", "add", "-A"])
        .path(&worktree)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-c",
        "user.email=ada@kiln.test",
        "-c",
        "user.name=Ada",
        "commit",
        "-m",
        "the change",
    ])
    .path(&worktree)
    .run()
    .await?
    .ensure_successful()?;

    Ok(support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap())
}

async fn push_commit_onto_main(repository: &app::models::Repository) -> laravel::Result<String> {
    use laravel::process::Process;

    let work = format!("{}-main", common::work_dir(repository.id));

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    Process::new(["git", "clone", &support::repository_dir(repository.id), "."])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    tokio::fs::write(format!("{work}/MAIN.md"), "base work\n").await?;

    Process::new(["git", "add", "-A"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-C",
        &work,
        "-c",
        "user.email=ada@kiln.test",
        "-c",
        "user.name=Ada",
        "commit",
        "-m",
        "base moves on",
    ])
    .run()
    .await?
    .ensure_successful()?;

    Process::new(["git", "push", "origin", "main:main"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(support::head_sha(repository.id, "main").await?.unwrap())
}

#[laravel::test]
async fn a_change_request_opens_from_an_issue_with_one_click(app: Application) -> laravel::Result<()> {
    let (repository, base_sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&author)
        .form([("title", "The kiln is cold"), ("body", "It won't light.")])
        .await
        .assert_redirect();

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/issues/{}/change-requests", issue.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(change_request.issue_id, Some(issue.id));
    assert_eq!(change_request.title, "The kiln is cold");
    assert_eq!(change_request.head_branch, "change/1");
    assert_eq!(support::head_sha(repository.id, "change/1").await?, Some(base_sha));

    // The issue page carries its change request in the page props.
    app.get(format!("/issues/{}", issue.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("change\\/1");

    Ok(())
}

#[laravel::test]
async fn the_discussion_is_shared_between_issue_and_change_request(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&author)
        .form([("title", "The kiln is cold")])
        .await
        .assert_redirect();

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/issues/{}/comments", issue.id))
        .acting_as(&author)
        .form([("body", "Try more fuel.")])
        .await
        .assert_redirect();

    app.post(format!("/issues/{}/change-requests", issue.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/comments", change_request.id))
        .acting_as(&author)
        .form([("body", "Lit it with a match.")])
        .await
        .assert_redirect();

    // One page shows the whole discussion: the issue's comment and the
    // request's own.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("Try more fuel.")
        .assert_see("Lit it with a match.");

    Ok(())
}

#[laravel::test]
async fn dispatching_an_agent_onto_a_change_request_requires_a_provider(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/agent-runs", change_request.id))
        .acting_as(&author)
        .json(serde_json::json!({ "prompt": "look around" }))
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn an_agent_handed_a_change_request_works_in_its_worktree(app: Application) -> laravel::Result<()> {
    use laravel::model::update;

    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    let mut author = author;
    update!(author {
        llm_api_key: "sk-test-key"
    })
    .await?;

    let agent_run = create!(app::models::AgentRun {
        user: &author,
        repository: &repository,
        change_request_id: Some(change_request.id),
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "Read the README in your working directory.".to_owned(),
        status: app::models::AgentStatus::Running,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let http = laravel::http::client::fake().with(
        "api.anthropic.com/*",
        laravel::http::client::sequence()
            .push(serde_json::json!({
                "id": "msg_1",
                "type": "message",
                "role": "assistant",
                "stop_reason": "tool_use",
                "content": [{ "type": "tool_use", "id": "tool_1", "name": "read_file", "input": { "path": "README.md" } }],
            }))
            .push(serde_json::json!({
                "id": "msg_2",
                "type": "message",
                "role": "assistant",
                "stop_reason": "end_turn",
                "content": [{ "type": "text", "text": "The README says kiln." }],
            })),
    );

    let run = app
        .workflow(app::workflows::AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    let agent_run = app::models::AgentRun::find_or_fail(agent_run.id).await?;

    assert_eq!(agent_run.status, app::models::AgentStatus::Succeeded);
    assert_eq!(agent_run.result.as_deref(), Some("The README says kiln."));

    // The run shows on the change request's page as part of the collaboration.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("Read the README in your working directory.");

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn an_agent_uses_only_its_configured_tools_and_reports_into_the_change_request(
    app: Application,
) -> laravel::Result<()> {
    use laravel::model::update;

    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    let mut author = author;
    update!(author {
        llm_api_key: "sk-test-key",
        agent_config: Some(laravel::db::Json(app::support::AgentConfig {
            tools: vec!["read_file".to_owned()],
            mcp_servers: vec![app::support::McpServer {
                name: "docs".to_owned(),
                url: "https://mcp.example.com/mcp".to_owned(),
                enabled: true,
                auth: None,
            }],
            skills: Vec::new(),
            plugins: Vec::new(),
        })),
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    let agent_run = create!(app::models::AgentRun {
        user: &author,
        repository: &repository,
        change_request_id: Some(change_request.id),
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "Search the docs for kiln.".to_owned(),
        status: app::models::AgentStatus::Running,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let initialize = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "serverInfo": { "name": "docs" },
            "sessionId": "sess-1",
        },
    });

    let http = laravel::http::client::fake()
        .with(
            "mcp.example.com/*",
            laravel::http::client::sequence()
                .push(initialize.clone()) // initialize
                .push(serde_json::json!({ "jsonrpc": "2.0", "id": 1, "result": {} })) // notifications/initialized
                .push(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": { "tools": [{
                        "name": "search",
                        "description": "Search the docs.",
                        "inputSchema": { "type": "object", "properties": { "q": { "type": "string" } } },
                    }] },
                })) // tools/list
                .push(initialize) // initialize for the call
                .push(serde_json::json!({ "jsonrpc": "2.0", "id": 1, "result": {} }))
                .push(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": { "content": [{ "type": "text", "text": "kiln fires changes." }] },
                })), // tools/call
        )
        .with(
            "api.anthropic.com/*",
            laravel::http::client::sequence()
                .push(serde_json::json!({
                    "id": "msg_1",
                    "type": "message",
                    "role": "assistant",
                    "stop_reason": "tool_use",
                    "content": [{
                        "type": "tool_use",
                        "id": "tool_1",
                        "name": "mcp__docs__search",
                        "input": { "q": "kiln" },
                    }],
                }))
                .push(serde_json::json!({
                    "id": "msg_2",
                    "type": "message",
                    "role": "assistant",
                    "stop_reason": "end_turn",
                    "content": [{ "type": "text", "text": "The docs say kiln fires changes." }],
                })),
        );

    let run = app
        .workflow(app::workflows::AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    let agent_run = app::models::AgentRun::find_or_fail(agent_run.id).await?;

    assert_eq!(agent_run.status, app::models::AgentStatus::Succeeded);
    assert_eq!(agent_run.result.as_deref(), Some("The docs say kiln fires changes."));

    // The MCP server was asked for its tools and then called.
    http.assert_sent(|request| request.url().contains("mcp.example.com") && request.data()["method"] == "tools/call");

    // Only the configured internal tools were offered to the model: read_file
    // yes, run_command no.
    http.assert_sent(|request| {
        request.url().contains("api.anthropic.com")
            && request.data()["tools"]
                .as_array()
                .is_some_and(|tools| tools.iter().any(|tool| tool["name"] == "mcp__docs__search"))
    });
    http.assert_not_sent(|request| {
        request.url().contains("api.anthropic.com")
            && request.data()["tools"]
                .as_array()
                .is_some_and(|tools| tools.iter().any(|tool| tool["name"] == "run_command"))
    });

    // The result was posted into the change request's discussion.
    let comment =
        app::models::IssueComment::first_where(app::models::IssueComment::change_request_id.eq(change_request.id))
            .await?
            .unwrap();

    assert_eq!(comment.body, "The docs say kiln fires changes.");

    let _ = http;
    Ok(())
}

#[laravel::test]
async fn the_journey_log_records_the_change_requests_whole_life(app: Application) -> laravel::Result<()> {
    use app::models::JourneyEvent;

    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/comments", change_request.id))
        .acting_as(&author)
        .form([("body", "On it.")])
        .await
        .assert_redirect();

    let kinds: Vec<String> = JourneyEvent::query()
        .filter(JourneyEvent::change_request_id.eq(change_request.id))
        .order_by(JourneyEvent::id.asc())
        .pluck(JourneyEvent::kind)
        .await?;

    assert_eq!(kinds, vec!["change_request.opened", "discussion.comment"]);

    // The record is kept, but the home no longer carries the journey feed.
    app.get("/")
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_dont_see("change request #1 opened");

    Ok(())
}

#[laravel::test]
async fn a_console_command_runs_in_the_worktree_and_captures_its_log(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Console commands in the worktree")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    app.post(format!("/change-requests/{}/files/console", change_request.id))
        .acting_as(&author)
        .form([("command", "echo hello from the worktree && false")])
        .await
        .assert_redirect();

    let run = app::models::ConsoleRun::first_where(app::models::ConsoleRun::change_request_id.eq(change_request.id))
        .await?
        .unwrap();

    // The dispatch already ran the command in the worktree and kept the log.
    assert_eq!(run.status, "failed");
    assert_eq!(run.output.as_deref(), Some("hello from the worktree\n"));

    // The worktree received the command: a file it writes is really there.
    app.post(format!("/change-requests/{}/files/console", change_request.id))
        .acting_as(&author)
        .form([("command", "echo stamped > marker.txt")])
        .await
        .assert_redirect();

    let run = app::models::ConsoleRun::query()
        .filter(app::models::ConsoleRun::change_request_id.eq(change_request.id))
        .order_by(app::models::ConsoleRun::id.desc())
        .first()
        .await?
        .unwrap();

    assert_eq!(run.status, "succeeded");

    let content = support::read_worktree_file(&change_request, "marker.txt").await?;

    assert_eq!(content, "stamped\n");

    // The command's log joined the search index.
    let owner = repository.user().first_or_fail().await?;

    app.get("/search?q=worktree")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("echo hello from the worktree");

    // The history records the command with its actor.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("marker.txt");

    Ok(())
}

#[laravel::test]
async fn a_diff_comment_anchors_to_its_line_and_joins_the_case_file(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Commented on the diff")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    support::write_worktree_file(&change_request, "docs/notes.md", "first\nsecond\nthird\n").await?;
    support::commit_worktree_as(&change_request, "the change", "Taylor", "taylor@kiln.test").await?;

    let diff = support::worktree_diff(&change_request).await?;

    // The editor's lines carry their new-side numbers: the anchor a comment
    // attaches to.
    let notes = diff.iter().find(|file| file.path == "docs/notes.md").unwrap();

    let numbers: Vec<Option<u64>> = notes.lines.iter().map(|line| line.number).collect();

    assert_eq!(numbers, vec![None, Some(1), Some(2), Some(3)]);

    app.post(format!("/change-requests/{}/diff-comments", change_request.id))
        .acting_as(&author)
        .form([
            ("path", "docs/notes.md"),
            ("line", "2"),
            ("body", "second reads oddly — say more?"),
        ])
        .await
        .assert_redirect();

    // The note lives on the diff page at its line.
    app.get(format!("/change-requests/{}/diff", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("second reads oddly — say more?")
        .assert_see(r#""line":2"#);

    // And the case file carries it with the discussion.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("on the diff")
        .assert_see("second reads oddly — say more?");

    // A viewer without write access can read but not comment.
    let reader = create!(app::models::User {
        name: "Riley".to_owned(),
        email: "riley@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: reader.id,
        role: app::models::Role::Read,
    })
    .await?;

    app.post(format!("/change-requests/{}/diff-comments", change_request.id))
        .acting_as(&reader)
        .form([("path", "docs/notes.md"), ("line", "2"), ("body", "me too")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_files_page_serializes_worktree_files_as_objects(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&repository.user().first_or_fail().await?)
        .form([("title", "Files contract")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    app.get(format!("/change-requests/{}/files", change_request.id))
        .acting_as(&repository.user().first_or_fail().await?)
        .await
        .assert_ok()
        .assert_see(r#""files":[{"path":"#);
    Ok(())
}

#[laravel::test]
async fn a_file_can_be_renamed_and_deleted_in_the_worktree(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "File actions")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    app.post(format!("/change-requests/{}/files/new", change_request.id))
        .acting_as(&owner)
        .form([("path", "notes.txt")])
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/files/rename", change_request.id))
        .acting_as(&owner)
        .form([("path", "notes.txt"), ("new_path", "docs/notes.txt")])
        .await
        .assert_redirect();

    let files = app::support::worktree_files(&change_request).await?;
    assert!(files.iter().any(|file| file.path == "docs/notes.txt"));
    assert!(!files.iter().any(|file| file.path == "notes.txt"));

    app.post(format!("/change-requests/{}/files/delete", change_request.id))
        .acting_as(&owner)
        .form([("path", "docs/notes.txt")])
        .await
        .assert_redirect();

    let files = app::support::worktree_files(&change_request).await?;
    assert!(!files.iter().any(|file| file.path == "docs/notes.txt"));

    Ok(())
}

async fn seed_write_author(repository: &app::models::Repository) -> laravel::Result<app::models::User> {
    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    Ok(author)
}

#[laravel::test]
async fn opening_a_change_request_on_a_non_default_base_cuts_the_head_from_that_base(
    app: Application,
) -> laravel::Result<()> {
    let (repository, main_sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let author = seed_write_author(&repository).await?;

    // A non-default base branch, one commit ahead of the default branch.
    common::seed_branch(&repository, "release").await?;
    let release_sha = support::head_sha(repository.id, "release").await?.unwrap();

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Land into release"), ("base_branch", "release")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(change_request.base_branch, "release");
    assert_eq!(change_request.head_branch, "change/1");

    // The head was cut from the chosen base, not from the default branch.
    assert_eq!(support::head_sha(repository.id, "change/1").await?, Some(release_sha));
    assert_ne!(support::head_sha(repository.id, "change/1").await?, Some(main_sha));

    Ok(())
}

#[laravel::test]
async fn opening_a_change_request_with_an_existing_head_branch_uses_it(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let author = seed_write_author(&repository).await?;

    common::seed_branch(&repository, "feature/x").await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "From an existing branch"), ("head_branch", "feature/x")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(change_request.head_branch, "feature/x");
    assert_eq!(change_request.base_branch, "main");
    assert_eq!(change_request.state, ChangeRequestState::Open);

    // The worktree is attached to the existing head, and no change/N branch was cut.
    assert!(
        tokio::fs::metadata(support::worktree_dir(change_request.id))
            .await
            .is_ok()
    );
    assert_eq!(support::head_sha(repository.id, "change/1").await?, None);

    Ok(())
}

#[laravel::test]
async fn a_duplicate_open_head_branch_links_to_the_existing_request(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let author = seed_write_author(&repository).await?;

    common::seed_branch(&repository, "feature/x").await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "First"), ("head_branch", "feature/x")])
        .await
        .assert_redirect();

    let first = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // A second open on the same head returns the existing request, not a new one.
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Duplicate"), ("head_branch", "feature/x")])
        .await
        .assert_redirect();

    let open = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.eq(repository.id)
                & ChangeRequest::head_branch.eq("feature/x")
                & ChangeRequest::state.eq(ChangeRequestState::Open),
        )
        .get()
        .await?;

    assert_eq!(open.len(), 1, "at most one open change request per head branch");
    assert_eq!(open[0].id, first.id);

    Ok(())
}

#[laravel::test]
async fn opening_a_change_request_refuses_a_base_that_does_not_exist(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let author = seed_write_author(&repository).await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Bad base"), ("base_branch", "nope")])
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn opening_a_change_request_refuses_base_equal_to_head(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let author = seed_write_author(&repository).await?;

    common::seed_branch(&repository, "feature/x").await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([
            ("title", "Same"),
            ("base_branch", "feature/x"),
            ("head_branch", "feature/x"),
        ])
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn landing_into_a_non_default_base_keeps_the_head_branch_and_removes_the_worktree(
    app: Application,
) -> laravel::Result<()> {
    let (repository, main_sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let author = seed_write_author(&repository).await?;

    common::seed_branch(&repository, "release").await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Land into release"), ("base_branch", "release")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();
    assert_eq!(change_request.base_branch, "release");

    let tip = push_commit_onto_change_branch(&repository, &change_request).await?;

    create!(Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip.clone(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, ChangeRequestState::Merged);

    // The chosen base fast-forwarded onto the passing tip...
    assert_eq!(support::head_sha(repository.id, "release").await?, Some(tip.clone()));
    // ...the default branch was not touched...
    assert_eq!(support::head_sha(repository.id, "main").await?, Some(main_sha));
    // ...and the head branch is kept while the worktree is gone.
    assert_eq!(support::head_sha(repository.id, "change/1").await?, Some(tip.clone()));
    assert!(
        tokio::fs::metadata(support::worktree_dir(change_request.id))
            .await
            .is_err()
    );

    Ok(())
}
