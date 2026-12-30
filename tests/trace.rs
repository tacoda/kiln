use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{AgentRun, AgentStatus, Build, BuildStatus, ChangeRequest, Membership, Role, User};
use app::support;

mod common;

/// Opens a change request as `author` on the seeded repository and returns it.
async fn open_change_request(
    app: &laravel::Application,
    repository: &app::models::Repository,
    author: &User,
    title: &str,
) -> laravel::Result<ChangeRequest> {
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(author)
        .form([("title", title)])
        .await
        .assert_redirect();

    Ok(
        ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap(),
    )
}

/// A second write member who can approve the change request.
async fn reviewer(repository: &app::models::Repository) -> laravel::Result<User> {
    let reviewer = create!(User {
        name: "Reviewer".to_owned(),
        email: "reviewer@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: reviewer.id,
        role: Role::Write,
    })
    .await?;

    Ok(reviewer)
}

/// A change request landed through the existing land action: its landing
/// commit traces to the request, the approval, the agent session, and the
/// deciding firing; commits that are not a landing commit honestly show as
/// unlinked.
#[laravel::test]
async fn a_landed_change_request_traces_its_commits_to_the_cr_and_sessions(app: Application) -> laravel::Result<()> {
    let (repository, root_sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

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

    let change_request = open_change_request(&app, &repository, &author, "Add the feature").await?;

    // Two commits on the change branch, as the browser would make them.
    support::write_worktree_file(&change_request, "docs/notes.md", "one\n").await?;
    support::commit_worktree_as(&change_request, "first note", "Abigail", "abigail@example.com").await?;
    let first_sha = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    support::write_worktree_file(&change_request, "docs/notes.md", "one\ntwo\n").await?;
    support::commit_worktree_as(&change_request, "second note", "Abigail", "abigail@example.com").await?;
    let tip = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    // The branch's passing firing at the tip, an agent session that worked
    // on the request, and a person's approval at the tip.
    let firing = create!(Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip.clone(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    let agent_run = create!(AgentRun {
        user: &author,
        repository: &repository,
        change_request: &change_request,
        build: &firing,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: "work the change".to_owned(),
        status: AgentStatus::Succeeded,
        file: true,
        input_tokens: 10,
        output_tokens: 5,
    })
    .await?;

    // The case file links its commits; each commit page carries the trace.
    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ChangeRequests/Show")
        .has_count("commits", 2)
        .equals("commits.0.sha", tip.clone());

    let reviewer = reviewer(&repository).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    // Land through the existing land action: fast-forward onto the tip.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.merge_commit_sha.as_deref(), Some(tip.as_str()));

    // The landing commit traces to the change request with its evidence.
    app.get(format!("/repositories/{}/commit/{tip}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Show")
        .equals("trace.linked", true)
        .equals("trace.role", "landing commit")
        .equals("trace.change_request.id", change_request.id as i64)
        .equals("trace.change_request.number", change_request.number)
        .equals("trace.change_request.title", "Add the feature")
        .equals("trace.change_request.state", "merged")
        .equals(
            "trace.change_request.url",
            format!("/change-requests/{}", change_request.id),
        )
        .equals("trace.firing.id", firing.id as i64)
        .has_count("trace.approvals", 1)
        .equals("trace.approvals.0.person.name", "Reviewer")
        .equals("trace.approvals.0.sha", tip.clone())
        .has_count("trace.agent_runs", 1)
        .equals("trace.agent_runs.0.status", "succeeded")
        .equals("trace.agent_runs.0.url", format!("/agent-runs/{}", agent_run.id));

    // An earlier commit of the landed branch is not itself a landing commit:
    // honestly unlinked (the case file links it, and the landing commit above
    // carries the full trace).
    app.get(format!("/repositories/{}/commit/{first_sha}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Show")
        .equals("trace.linked", false);

    // The root commit predates the change request: honestly unlinked.
    app.get(format!("/repositories/{}/commit/{root_sha}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Show")
        .equals("trace.linked", false);

    // The commit history badges the landing commit with its request.
    app.get(format!("/repositories/{}/commits/main", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Index")
        .equals("commits.0.sha", tip.clone())
        .equals("commits.0.change_request.number", change_request.number)
        .equals(
            "commits.0.change_request.url",
            format!("/change-requests/{}", change_request.id),
        )
        .equals("commits.1.sha", first_sha.clone())
        .equals("commits.1.change_request", serde_json::Value::Null)
        .equals("commits.2.sha", root_sha.clone())
        .equals("commits.2.change_request", serde_json::Value::Null);

    Ok(())
}

/// The blame view maps a file's lines across two commits on the selected ref,
/// each line carrying author, date, short sha, and subject.
#[laravel::test]
async fn blame_maps_lines_across_two_commits_on_the_selected_ref(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    let all = support::list_commits(repository.id, "main", 100).await?;
    let root = all
        .iter()
        .find(|commit| commit.subject == "the root commit")
        .unwrap()
        .clone();

    // A new commit on its own branch appends one line to docs/guide.md, so
    // the first three lines still belong to the root commit.
    common::seed_branch_with_files(
        &repository,
        "trace-test",
        &[("docs/guide.md", "# Guide\n\nSteps.\n\nMore steps.\n")],
    )
    .await?;

    let head = support::head_sha(repository.id, "trace-test").await?.unwrap();

    app.get(format!(
        "/repositories/{}/code/docs/guide.md?ref=trace-test&trace=1",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .component("Code/Show")
    .equals("file.path", "docs/guide.md")
    .equals("blame.supported", true)
    .equals("blame.truncated", false)
    .has_count("blame.lines", 5)
    .equals("blame.lines.0.line", 1)
    .equals("blame.lines.0.sha", root.sha.clone())
    .equals("blame.lines.0.author", "Taylor")
    .equals("blame.lines.0.subject", "the root commit")
    .equals("blame.lines.2.sha", root.sha.clone())
    .equals("blame.lines.3.line", 4)
    .equals("blame.lines.3.sha", head.clone())
    .equals("blame.lines.4.line", 5)
    .equals("blame.lines.4.sha", head.clone())
    .equals("blame.lines.4.subject", "trace-test")
    // The fallback list names both commits that touched the file.
    .has_count("blame.commits", 2)
    .equals("blame.commits.0.sha", head.clone())
    .equals("blame.commits.1.sha", root.sha.clone());

    // Without ?trace=1 the page carries no blame payload.
    app.get(format!(
        "/repositories/{}/code/docs/guide.md?ref=trace-test",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("blame", serde_json::Value::Null);

    Ok(())
}

/// Binary and oversized files never get per-line blame: the trace view reports
/// why and offers the commits-that-touched-this-file list instead. Text files
/// blame normally. Unsafe paths and missing refs are clean refusals.
#[laravel::test]
async fn blame_guards_binary_oversized_and_unsafe_paths(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    let commits = support::list_commits(repository.id, "main", 100).await?;
    let bump = commits
        .iter()
        .find(|commit| commit.subject == "bump the version")
        .unwrap()
        .clone();
    let root = commits
        .iter()
        .find(|commit| commit.subject == "the root commit")
        .unwrap()
        .clone();

    // A text file blames normally: src/main.rs line 2 is the bump, the
    // unchanged braces around it stay with the root commit.
    app.get(format!(
        "/repositories/{}/code/src/main.rs?ref=main&trace=1",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .component("Code/Show")
    .equals("blame.supported", true)
    .has_count("blame.lines", 3)
    .equals("blame.lines.0.sha", root.sha.clone())
    .equals("blame.lines.0.author", "Taylor")
    .equals("blame.lines.1.sha", bump.sha.clone())
    .equals("blame.lines.1.author", "Ada")
    .equals("blame.lines.1.subject", "bump the version")
    .equals("blame.lines.2.sha", root.sha.clone())
    .has_count("blame.commits", 2);

    // The binary image is refused line-by-line, with the fallback list.
    app.get(format!(
        "/repositories/{}/code/assets/logo.png?ref=main&trace=1",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .component("Code/Show")
    .equals("blame.supported", false)
    .equals("blame.reason", "binary file")
    .has_count("blame.lines", 0)
    .has_count("blame.commits", 1);

    // The oversized text file gets the size guard and the fallback list.
    app.get(format!("/repositories/{}/code/big.txt?ref=main&trace=1", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Code/Show")
        .equals("blame.supported", false)
        .equals("blame.reason", "1500000 bytes is too large to trace line by line")
        .has_count("blame.lines", 0)
        .has_count("blame.commits", 1);

    // A directory is not a file: no blame payload, still the page.
    app.get(format!("/repositories/{}/code/src?ref=main&trace=1", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Code/Show")
        .equals("file", serde_json::Value::Null)
        .equals("blame", serde_json::Value::Null);

    // Path traversal is refused before git runs.
    app.get(format!(
        "/repositories/{}/code/..%2F..%2Fetc?ref=main&trace=1",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_status(400);

    // A ref that does not exist is a clean refusal, trace or not.
    app.get(format!(
        "/repositories/{}/code/src/main.rs?ref=ghost&trace=1",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_status(409)
    .assert_see("does not exist");

    Ok(())
}

/// The trace views enforce RepositoryPolicy::view: a stranger gets 403 on the
/// commit trace, the blame, and the commit history; a read member gets them.
#[laravel::test]
async fn trace_views_enforce_the_view_permission(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    let stranger = create!(User {
        name: "Mallory".to_owned(),
        email: "mallory@example.com".to_owned(),
        password: "password",
    })
    .await?;

    let reader = create!(User {
        name: "Reader".to_owned(),
        email: "reader@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: reader.id,
        role: Role::Read,
    })
    .await?;

    let head = support::head_sha(repository.id, "main").await?.unwrap();

    app.get(format!("/repositories/{}/commit/{head}", repository.id))
        .acting_as(&stranger)
        .await
        .assert_status(403);

    app.get(format!(
        "/repositories/{}/code/src/main.rs?ref=main&trace=1",
        repository.id
    ))
    .acting_as(&stranger)
    .await
    .assert_status(403);

    app.get(format!("/repositories/{}/commits/main", repository.id))
        .acting_as(&stranger)
        .await
        .assert_status(403);

    // A read-only member sees the trace and the blame.
    app.get(format!("/repositories/{}/commit/{head}", repository.id))
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Show")
        .equals("trace.linked", false);

    app.get(format!(
        "/repositories/{}/code/src/main.rs?ref=main&trace=1",
        repository.id
    ))
    .acting_as(&reader)
    .await
    .assert_ok()
    .assert_inertia()
    .component("Code/Show")
    .equals("blame.supported", true)
    .has_count("blame.lines", 3);

    app.get(format!("/repositories/{}/commits/main", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}
