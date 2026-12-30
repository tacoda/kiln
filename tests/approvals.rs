use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{
    Build, BuildStatus, BuildStep, ChangeRequest, DeployApproval, Membership, Repository, Role, StepStatus, User,
};

mod common;

async fn reviewer(repository: &Repository) -> laravel::Result<User> {
    let reviewer = create!(User {
        name: "Reviewer",
        email: "reviewer@example.com",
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

#[laravel::test]
async fn a_persons_approval_satisfies_the_declared_review(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    // No agent reported, so the landing is refused.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    // The author cannot approve their own change.
    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("author cannot approve their own change");

    // Another write member reads the case file and approves.
    let reviewer = reviewer(&repository).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    // The approval is recorded as evidence on the request's history, at a commit.
    let approved =
        app::models::JourneyEvent::first_where(app::models::JourneyEvent::kind.eq("change_request.approved"))
            .await?
            .unwrap();

    assert!(
        approved.summary.contains("approved change request #1 at"),
        "{}",
        approved.summary
    );

    // The decision can land on a person's approval alone.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let change_request = ChangeRequest::find_or_fail(change_request.id).await?;
    assert_eq!(change_request.state, app::models::ChangeRequestState::Merged);

    Ok(())
}

#[laravel::test]
async fn a_person_cannot_approve_twice(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = reviewer(&repository).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_status(409)
        .assert_see("you already approved");

    let approvals = app::models::ChangeRequestApproval::query()
        .filter(app::models::ChangeRequestApproval::change_request_id.eq(change_request.id))
        .count()
        .await?;

    assert_eq!(approvals, 1);

    Ok(())
}

#[laravel::test]
async fn a_new_tip_makes_an_approval_stale(app: Application) -> laravel::Result<()> {
    let (repository, author, change_request) = common::seed_reviewed_change_request(&app).await?;

    let reviewer = reviewer(&repository).await?;

    app.post(format!("/change-requests/{}/approvals", change_request.id))
        .acting_as(&reviewer)
        .await
        .assert_redirect();

    // A new commit moves the branch tip.
    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[("src/lib.rs", "pub fn changed() {}\n")],
    )
    .await?;

    let tip = app::support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    // A firing at the new tip passes; the old approval still names the old commit.
    create!(app::models::Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip,
        status: app::models::BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("approval is for an older commit");

    Ok(())
}

/// T4 (architectural, observed through the public approval route): a deploy
/// job that names an environment waits for a person's approval and runs only
/// on the default branch, while a plain job with environment_vars receives
/// its ENV_* values in the same run.
#[laravel::test]
async fn a_deploy_job_with_an_environment_waits_for_a_person_and_runs_only_on_the_default_branch(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    // The target environment: a plain host and a secret token.
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "production"),
            (
                "variables",
                "DEPLOY_HOST=target.example\nsecret:DEPLOY_TOKEN=deploy-token-77aa",
            ),
        ])
        .await
        .assert_redirect();

    let workflow = r#"name = "release"
on = "push"

[jobs.build]
environment_vars = "production"
steps = [{ run = "echo host=$ENV_DEPLOY_HOST" }]

[jobs.deploy]
environment = "production"
steps = [{ run = "echo deploying to $ENV_DEPLOY_HOST with $ENV_DEPLOY_TOKEN" }]
"#;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/release.toml", workflow)]).await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    // On the default branch the run suspends at the deploy gate: the approval
    // row is pending and the deploy's steps have not run.
    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq("main"))
        .first_or_fail()
        .await?;

    assert_eq!(build.status, BuildStatus::Running);

    let approval = DeployApproval::query()
        .filter(DeployApproval::build_id.eq(build.id) & DeployApproval::job.eq("deploy"))
        .first_or_fail()
        .await?;

    assert_eq!(approval.decision, "pending");
    assert!(approval.user_id.is_none());

    let deploy_step_name = "deploy / echo deploying to $ENV_DEPLOY_HOST with $ENV_DEPLOY_TOKEN";
    let deploy_step_before = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq(deploy_step_name))
        .first_or_fail()
        .await?;

    assert_eq!(
        deploy_step_before.status,
        StepStatus::Pending,
        "the deploy job ran before any person approved it"
    );
    assert!(
        deploy_step_before.output.is_none(),
        "the deploy job produced output before any person approved it"
    );

    // The plain job named environment_vars and received its ENV_* values.
    let plain_step = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq("build / echo host=$ENV_DEPLOY_HOST"))
        .first_or_fail()
        .await?;

    let plain_output = plain_step.output.clone().unwrap_or_default();
    assert!(
        plain_output.contains("host=target.example"),
        "the plain job's step saw its ENV_* value: {plain_output}"
    );

    // A person approves through the public route; the decision is recorded
    // with who and when, and only then the deploy runs.
    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&owner)
        .form([("job", "deploy"), ("decision", "approved")])
        .await
        .assert_redirect();

    let approval = DeployApproval::find_or_fail(approval.id).await?;
    assert_eq!(approval.decision, "approved");
    assert_eq!(approval.user_id, Some(owner.id));
    assert!(approval.decided_at.is_some());

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Succeeded);

    let deploy_step = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq(deploy_step_name))
        .first_or_fail()
        .await?;

    assert_eq!(deploy_step.status, StepStatus::Succeeded);

    // The deploy's steps got the environment's values; the secret is masked
    // in the stored log, never the raw value.
    let deploy_output = deploy_step.output.clone().unwrap_or_default();
    assert!(
        deploy_output.contains("deploying to target.example with [redacted]"),
        "the deploy's step saw the environment's values, secret masked: {deploy_output}"
    );
    assert!(
        !deploy_output.contains("deploy-token-77aa"),
        "the raw secret is absent from the deploy's stored log: {deploy_output}"
    );

    // On a non-default branch the same workflow runs its plain jobs only: no
    // approval gate is opened and no deploy step runs.
    common::seed_branch_with_files(
        &repository,
        "feature/x",
        &[
            (".kiln/workflows/release.toml", workflow),
            ("notes.txt", "a commit of its own on the feature branch\n"),
        ],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: vec!["feature/x".to_owned()],
    })
    .await;

    let side_build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq("feature/x"))
        .first_or_fail()
        .await?;

    assert_eq!(side_build.status, BuildStatus::Succeeded);

    let gates = DeployApproval::query()
        .filter(DeployApproval::build_id.eq(side_build.id))
        .count()
        .await?;

    assert_eq!(gates, 0, "a deploy job never opens its gate off the default branch");

    let deploy_ran_after = BuildStep::query()
        .filter(BuildStep::build_id.eq(side_build.id) & BuildStep::name.eq(deploy_step_name))
        .count()
        .await?;

    assert_eq!(deploy_ran_after, 0, "a deploy job never runs off the default branch");

    Ok(())
}
