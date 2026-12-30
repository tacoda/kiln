use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{AgentRun, Build, BuildStep, ChangeRequest, StepStatus, User};

mod common;

/// Seeds an open change request and a failed firing on its branch, with one
/// failing step that logged why it failed.
async fn seed_failed_firing(
    app: &Application,
) -> laravel::Result<(app::models::Repository, User, ChangeRequest, Build)> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(User {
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
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "The agent can heal this")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    let build = create!(Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: "deadbeefdeadbeef".to_owned(),
        status: app::models::BuildStatus::Failed,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    create!(BuildStep {
        build: &build,
        name: "cargo test".to_owned(),
        status: StepStatus::Failed,
        output: Some("error[E0308]: mismatched types in users.rs".to_owned()),
    })
    .await?;

    Ok((repository, author, change_request, build))
}

#[laravel::test]
async fn a_failed_firing_hands_its_logs_to_an_agent_on_the_change_request(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request, build) = seed_failed_firing(&app).await?;

    app.post(format!("/builds/{}/agent-fix", build.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let agent_run = AgentRun::first_where(AgentRun::build_id.eq(build.id)).await?.unwrap();

    assert_eq!(agent_run.change_request_id, Some(change_request.id));
    assert!(agent_run.prompt.contains("cargo test"), "{}", agent_run.prompt);
    assert!(agent_run.prompt.contains("error[E0308]"), "{}", agent_run.prompt);
    assert!(agent_run.prompt.contains(change_request.head_branch.as_str()));

    Ok(())
}

#[laravel::test]
async fn a_passing_firing_needs_no_healing(app: Application) -> laravel::Result<()> {
    let (_repository, _author, _change_request, build) = seed_failed_firing(&app).await?;

    let build = Build::find_or_fail(build.id).await?;
    let mut build = build;
    laravel::model::update!(build {
        status: app::models::BuildStatus::Succeeded,
    })
    .await?;

    app.post(format!("/builds/{}/agent-fix", build.id))
        .acting_as(&User::first_where(User::name.eq("Abigail")).await?.unwrap())
        .await
        .assert_status(409)
        .assert_see("already passed");

    Ok(())
}

#[laravel::test]
async fn a_default_branch_firing_has_no_change_request_to_heal(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = create!(User {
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

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "deadbeefdeadbeef".to_owned(),
        status: app::models::BuildStatus::Failed,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    app.post(format!("/builds/{}/agent-fix", build.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    Ok(())
}
