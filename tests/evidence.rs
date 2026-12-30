use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{AgentRun, AgentStatus, Build, BuildStatus, ChangeRequest, JourneyEvent};

mod common;

const CI_TOML: &str = r#"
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

async fn seed_reviewed_change_request(
    app: &Application,
) -> laravel::Result<(app::models::Repository, app::models::User, ChangeRequest)> {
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
        .form([("title", "Reviewed by the kiln")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[(".kiln/workflows/ci.toml", CI_TOML)],
    )
    .await?;

    // The change branch fires; no provider is connected, so the declared
    // review skips with a recorded notice.
    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    Ok((repository, author, change_request))
}

#[laravel::test]
async fn a_declared_review_blocks_landing_until_it_reports(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = seed_reviewed_change_request(&app).await?;

    let firing = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .first_or_fail()
        .await?;
    assert_eq!(firing.status, BuildStatus::Succeeded);

    // The kiln refuses the decision: the declared review never reported,
    // and the page says why.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("the declared review hasn't reported on firing");

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Open);

    // A review that reported on the firing is the missing evidence.
    create!(AgentRun {
        user: &author,
        repository: &repository,
        build: &firing,
        provider: "anthropic",
        model: "claude-test",
        prompt: "review the diff",
        status: AgentStatus::Succeeded,
        result: Some("the diff reads well".to_owned()),
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    // The landing cites the evidence it was decided on.
    let landing = JourneyEvent::first_where(JourneyEvent::kind.eq("change_request.landed"))
        .await?
        .unwrap();

    assert!(
        landing.summary.contains(&format!("decided on firing #{}", firing.id)),
        "summary: {}",
        landing.summary
    );
    assert!(landing.summary.contains("review run #"), "summary: {}", landing.summary);

    Ok(())
}

#[laravel::test]
async fn a_workflow_without_a_review_needs_only_a_passing_firing(app: Application) -> laravel::Result<()> {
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
        .form([("title", "No review declared")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // No workflow on the branch declares a review; a passing firing at the
    // tip is enough evidence.
    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[("src/lib.rs", "pub fn ready() {}\n")],
    )
    .await?;

    let tip = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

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

    Ok(())
}
