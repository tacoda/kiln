use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{AgentRun, AgentStatus, Build, BuildStatus, ChangeRequest, Membership, Repository, Role, User};
use app::workflows::definition;

mod common;

/// A workflow declaring an explicit [review] policy of two human approvals,
/// with the agent report not counting.
const POLICY_TWO_HUMANS: &str = r#"
name = "CI"
on = ["push", "change_request"]

[review]
approvals = 2
agent = false

[jobs.test]
steps = [
    { run = "echo testing" },
]
"#;

/// A workflow declaring two approvals where a succeeded agent report on the
/// passing firing fills one slot.
const POLICY_AGENT_FILLS_ONE: &str = r#"
name = "CI"
on = ["push", "change_request"]

[review]
approvals = 2
agent = true

[jobs.test]
steps = [
    { run = "echo testing" },
]
"#;

/// A workflow declaring one approval, with the agent report not counting.
const POLICY_ONE_HUMAN: &str = r#"
name = "CI"
on = ["push", "change_request"]

[review]
approvals = 1
agent = false

[jobs.test]
steps = [
    { run = "echo testing" },
]
"#;

/// A workflow with both a kiln/agent step and an explicit [review] table: the
/// table is authoritative over the legacy agent step.
const POLICY_OVER_LEGACY_AGENT: &str = r#"
name = "CI"
on = ["push", "change_request"]

[review]
approvals = 1
agent = false

[jobs.test]
steps = [
    { run = "echo testing" },
]

[jobs.review]
needs = ["test"]
steps = [
    { uses = "kiln/agent", with = { prompt = "review the diff" } },
]
"#;

/// The legacy shape: a kiln/agent step and no [review] table.
const LEGACY_AGENT_STEP: &str = r#"
name = "CI"
on = ["push", "change_request"]

[jobs.test]
steps = [
    { run = "echo testing" },
]

[jobs.review]
needs = ["test"]
steps = [
    { uses = "kiln/agent", with = { prompt = "review the diff" } },
]
"#;

/// Seeds a repository, opens change request #1 (`change/1`), writes the given
/// workflow onto its head branch, and records a passing firing at the tip.
/// Returns the repository, the author, the request, and the tip sha.
async fn seed_policy_change_request(
    app: &Application,
    workflow: &str,
) -> laravel::Result<(Repository, User, ChangeRequest, String)> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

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
        .form([("title", "Policy reviewed")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[(".kiln/workflows/ci.toml", workflow)],
    )
    .await?;

    let tip = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    // The passing firing at the tip the landing is decided on.
    create!(Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip.clone(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    Ok((repository, author, change_request, tip))
}

/// Creates another write member of the repository, a valid reviewer.
async fn write_member(repository: &Repository, name: &str, email: &str) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: email.to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role: Role::Write,
    })
    .await?;

    Ok(user)
}

/// The latest firing on the change request's head branch.
async fn latest_firing(repository: &Repository, change_request: &ChangeRequest) -> laravel::Result<Build> {
    Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .order_by(Build::id.desc())
        .first_or_fail()
        .await
}

/// Records a succeeded agent report on the firing, as the kiln/agent step
/// would leave it.
async fn agent_reported(author: &User, repository: &Repository, firing: &Build) -> laravel::Result<AgentRun> {
    create!(AgentRun {
        user: author,
        repository: repository,
        build: firing,
        provider: "anthropic",
        model: "claude-test",
        prompt: "review the diff",
        status: AgentStatus::Succeeded,
        result: Some("the diff reads well".to_owned()),
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await
}

#[laravel::test]
async fn the_review_table_parses_strictly_and_names_the_file(app: Application) -> laravel::Result<()> {
    let _ = app;

    // A valid explicit policy parses.
    let workflow = definition::parse(
        ".kiln/workflows/ci.toml",
        "on = \"push\"\n\n[review]\napprovals = 2\nagent = true\n\n[jobs.test]\nsteps = [{ run = \"echo hi\" }]\n",
    )
    .unwrap();

    let review = workflow.review.expect("the [review] table parses");
    assert_eq!(review.approvals, Some(2));
    assert_eq!(review.agent, Some(true));

    // No [review] table: the field is absent and the legacy behaviour applies.
    let plain = definition::parse(
        ".kiln/workflows/ci.toml",
        "on = \"push\"\n\n[jobs.test]\nsteps = [{ run = \"echo hi\" }]\n",
    )
    .unwrap();
    assert!(plain.review.is_none());

    // approvals = 0 is rejected, naming the file.
    let error = definition::parse(
        ".kiln/workflows/ci.toml",
        "on = \"push\"\n\n[review]\napprovals = 0\n\n[jobs.test]\nsteps = [{ run = \"echo hi\" }]\n",
    )
    .unwrap_err()
    .to_string();

    assert!(error.contains(".kiln/workflows/ci.toml"), "names the file: {error}");
    assert!(error.contains("[review] approvals must be an integer >= 1"), "{error}");

    // A [review] table without approvals is rejected the same way.
    let error = definition::parse(
        ".kiln/workflows/ci.toml",
        "on = \"push\"\n\n[review]\nagent = true\n\n[jobs.test]\nsteps = [{ run = \"echo hi\" }]\n",
    )
    .unwrap_err()
    .to_string();

    assert!(error.contains(".kiln/workflows/ci.toml"), "names the file: {error}");
    assert!(error.contains("[review] approvals must be an integer >= 1"), "{error}");

    // An unknown key inside [review] is rejected, naming the file.
    let error = definition::parse(
        ".kiln/workflows/ci.toml",
        "on = \"push\"\n\n[review]\napprovals = 1\nbogus = 1\n\n[jobs.test]\nsteps = [{ run = \"echo hi\" }]\n",
    )
    .unwrap_err()
    .to_string();

    assert!(error.contains(".kiln/workflows/ci.toml"), "names the file: {error}");

    // A wrong-typed agent value is rejected, naming the file.
    let error = definition::parse(
        ".kiln/workflows/ci.toml",
        "on = \"push\"\n\n[review]\napprovals = 1\nagent = \"yes\"\n\n[jobs.test]\nsteps = [{ run = \"echo hi\" }]\n",
    )
    .unwrap_err()
    .to_string();

    assert!(error.contains(".kiln/workflows/ci.toml"), "names the file: {error}");

    Ok(())
}

#[laravel::test]
async fn an_explicit_review_policy_counts_distinct_current_approvals(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_policy_change_request(&app, POLICY_TWO_HUMANS).await?;

    // No approvals yet: the landing is refused naming the exact count.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("approvals 0 of 2");

    // One distinct non-author approval: still refused.
    let reviewer_one = write_member(&repository, "Reviewer One", "one@example.com").await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer_one)
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("approvals 1 of 2");

    // A second distinct non-author approval at the tip satisfies the policy.
    let reviewer_two = write_member(&repository, "Reviewer Two", "two@example.com").await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer_two)
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Merged);

    Ok(())
}

#[laravel::test]
async fn an_agent_report_fills_one_slot_when_the_policy_allows_it(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_policy_change_request(&app, POLICY_AGENT_FILLS_ONE).await?;

    let firing = latest_firing(&repository, &change_request).await?;
    agent_reported(&author, &repository, &firing).await?;

    // The agent report fills one of the two slots, so one human approval
    // suffices.
    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Merged);

    Ok(())
}

#[laravel::test]
async fn an_agent_report_does_not_count_when_agent_is_false(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_policy_change_request(&app, POLICY_ONE_HUMAN).await?;

    let firing = latest_firing(&repository, &change_request).await?;
    agent_reported(&author, &repository, &firing).await?;

    // The agent report is ignored: the one required human approval is missing.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("approvals 0 of 1");

    Ok(())
}

#[laravel::test]
async fn an_explicit_policy_overrides_the_legacy_agent_step(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_policy_change_request(&app, POLICY_OVER_LEGACY_AGENT).await?;

    // The legacy kiln/agent behaviour would accept the agent report alone;
    // the explicit [review] table is authoritative and refuses.
    let firing = latest_firing(&repository, &change_request).await?;
    agent_reported(&author, &repository, &firing).await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("approvals 0 of 1");

    Ok(())
}

#[laravel::test]
async fn without_a_review_table_the_legacy_agent_step_behaviour_is_preserved(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request, _tip) = seed_policy_change_request(&app, LEGACY_AGENT_STEP).await?;

    // No agent reported, so the landing is refused with the legacy message.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("the declared review hasn't reported on firing");

    // One human approval at the tip satisfies the legacy declared review.
    let reviewer = write_member(&repository, "Reviewer", "reviewer@example.com").await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Merged);

    Ok(())
}
