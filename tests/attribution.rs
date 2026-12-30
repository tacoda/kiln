use laravel::model::{create, update};
use laravel::process::Process;
use laravel::testing::prelude::*;

use app::models::{AgentRun, ChangeRequest, Membership, Role, User};
use app::support;

mod common;

async fn git_output(repository: &app::models::Repository, args: &[&str]) -> laravel::Result<String> {
    let mut full: Vec<String> = ["git", "--git-dir", &support::repository_dir(repository.id)]
        .iter()
        .map(|arg| arg.to_string())
        .collect();

    full.extend(args.iter().map(|arg| arg.to_string()));

    let result = Process::new(&full).run().await?.ensure_successful()?;

    Ok(result.output().trim().to_owned())
}

/// A browser commit carries the signed-in user's name and email.
#[laravel::test]
async fn a_browser_commit_is_authored_by_the_signed_in_user(app: Application) -> laravel::Result<()> {
    let (repository, _owner) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Attributed work")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&author)
        .form([("path", "docs/notes.md"), ("content", "from the browser\n")])
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/files/commit", change_request.id))
        .acting_as(&author)
        .form([("message", "a browser commit")])
        .await
        .assert_redirect();

    let tip = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    let identity = git_output(&repository, &["log", "-1", "--format=%an <%ae>", &tip]).await?;

    assert_eq!(identity, "Abigail <abigail@example.com>");

    // The commit list shows the author too.
    let commits = support::branch_commits(repository.id, "main", &change_request.head_branch).await?;

    assert_eq!(commits[0].author, "Abigail");
    assert_eq!(commits[0].email, "abigail@example.com");

    Ok(())
}

/// An agent's filed work commits as the distinct kiln-agent identity.
#[laravel::test]
async fn an_agent_filed_commit_uses_the_kiln_agent_identity(app: Application) -> laravel::Result<()> {
    let (repository, _owner) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Agent work")])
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

    let agent_run = create!(AgentRun {
        user: &author,
        repository: &repository,
        change_request_id: Some(change_request.id),
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "Write AGENT.md in your working directory.".to_owned(),
        status: app::models::AgentStatus::Running,
        file: true,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    let _http = laravel::http::client::fake().with(
        "api.anthropic.com/*",
        laravel::http::client::sequence()
            .push(serde_json::json!({
                "id": "msg_1",
                "type": "message",
                "role": "assistant",
                "stop_reason": "tool_use",
                "content": [{ "type": "tool_use", "id": "tool_1", "name": "run_command", "input": { "command": "echo agent work > AGENT.md" } }],
            }))
            .push(serde_json::json!({
                "id": "msg_2",
                "type": "message",
                "role": "assistant",
                "stop_reason": "end_turn",
                "content": [{ "type": "text", "text": "Wrote AGENT.md." }],
            })),
    );

    let run = app
        .workflow(app::workflows::AgentSession {
            agent_run_id: agent_run.id,
        })
        .await;

    run.assert_completed();

    let tip = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .expect("the agent's work committed");

    let identity = git_output(&repository, &["log", "-1", "--format=%an <%ae>", &tip]).await?;

    assert_eq!(
        identity,
        format!("{} <{}>", support::AGENT_COMMIT_NAME, support::AGENT_COMMIT_EMAIL)
    );

    // The history view shows the agent identity, distinct from any person.
    let commits = support::branch_commits(repository.id, "main", &change_request.head_branch).await?;

    assert_eq!(commits[0].author, "kiln-agent");
    assert_eq!(commits[0].email, "agent@kiln.local");
    assert!(commits[0].subject.starts_with("agent: "));

    Ok(())
}

/// A browser rebase rewrites commits with the signed-in user as committer
/// (the original author is preserved).
#[laravel::test]
async fn a_browser_rebase_keeps_the_author_and_names_the_user_as_committer(app: Application) -> laravel::Result<()> {
    let (repository, _owner) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Rebased work")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // The author commits a change in the worktree.
    support::write_worktree_file(&change_request, "docs/notes.md", "fresh\n").await?;
    support::commit_worktree_as(&change_request, "the change", "Abigail", "abigail@example.com").await?;

    // The base branch moves on a different file, so the rebase is clean.
    let work = format!("{}-base", common::work_dir(repository.id));
    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    Process::new(["git", "clone", &support::repository_dir(repository.id), "."])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;
    tokio::fs::write(format!("{work}/MAIN.md"), "base moves\n").await?;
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
        "user.name=Taylor",
        "-c",
        "user.email=taylor@example.com",
        "commit",
        "-m",
        "base moves",
    ])
    .run()
    .await?
    .ensure_successful()?;
    Process::new(["git", "-C", &work, "push", "origin", "main:main"])
        .run()
        .await?
        .ensure_successful()?;
    tokio::fs::remove_dir_all(&work).await.ok();

    app.post(format!("/change-requests/{}/rebases", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let tip = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    // The rewritten commit keeps Abigail as author and names her as committer.
    let author_line = git_output(&repository, &["log", "-1", "--format=%an <%ae>", &tip]).await?;
    let committer_line = git_output(&repository, &["log", "-1", "--format=%cn <%ce>", &tip]).await?;

    assert_eq!(author_line, "Abigail <abigail@example.com>");
    assert_eq!(committer_line, "Abigail <abigail@example.com>");

    Ok(())
}
