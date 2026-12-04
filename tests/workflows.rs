use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, BuildStep, ChangeRequest, StepStatus};
use app::workflows::BuildPipeline;
use app::workflows::definition::{self, StepKind};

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

/// Seeds a repository and opens change request #1 (`change/1`), returning
/// the repository, the author, and the request.
async fn seed_with_change_request(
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
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    Ok((repository, author, change_request))
}

#[laravel::test]
async fn workflow_parsing_is_strict_and_names_the_file(app: Application) -> laravel::Result<()> {
    let _ = app;

    let workflow = definition::parse(".kiln/workflows/ci.toml", CI_TOML).unwrap();

    assert!(workflow.trigger.fires_on("main"));
    assert!(workflow.trigger.fires_on("change/1"));
    assert!(workflow.trigger.fires_on("feature/x"));

    let manual = definition::parse(
        ".kiln/workflows/nightly.toml",
        "on = \"manual\"\n\n[jobs.build]\nsteps = [{ run = \"echo hi\" }]",
    )
    .unwrap();

    assert!(!manual.trigger.fires_on("main"));
    assert!(!manual.trigger.fires_on("change/1"));

    let broken = definition::parse(
        ".kiln/workflows/bad.toml",
        "on = \"push\"\n\n[jobs.build]\nsteps = \"nope\"",
    );

    let error = broken.unwrap_err().to_string();

    assert!(
        error.contains(".kiln/workflows/bad.toml"),
        "the error names the file: {error}"
    );

    Ok(())
}

#[laravel::test]
async fn a_push_to_a_change_branch_fires_its_workflow(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request) = seed_with_change_request(&app).await?;

    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[(".kiln/workflows/ci.toml", CI_TOML)],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .first_or_fail()
        .await?;

    assert_eq!(build.status, BuildStatus::Succeeded);

    let steps = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .order_by(BuildStep::id.asc())
        .get()
        .await?;

    let names: Vec<&str> = steps.iter().map(|step| step.name.as_str()).collect();

    assert!(names.contains(&"test / echo testing"), "steps: {names:?}");
    assert!(names.contains(&"review / kiln/agent"), "steps: {names:?}");

    // No LLM provider is connected, so the optional agent step is skipped
    // with a recorded notice instead of failing.
    let review = steps.iter().find(|step| step.name == "review / kiln/agent").unwrap();

    assert_eq!(review.status, StepStatus::Succeeded);
    assert!(
        review
            .output
            .as_deref()
            .unwrap()
            .contains("skipped: no LLM provider connected")
    );

    Ok(())
}

#[laravel::test]
async fn a_workflow_with_broken_toml_fails_the_firing_loudly(app: Application) -> laravel::Result<()> {
    let (repository, _author, change_request) = seed_with_change_request(&app).await?;

    common::seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[(
            ".kiln/workflows/bad.toml",
            "on = \"push\"\n\n[jobs.build]\nsteps = \"nope\"",
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .first_or_fail()
        .await?;

    assert_eq!(build.status, BuildStatus::Failed);

    let step = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq("load workflows"))
        .first_or_fail()
        .await?;

    assert_eq!(step.status, StepStatus::Failed);
    assert!(step.output.as_deref().unwrap().contains(".kiln/workflows/bad.toml"));

    Ok(())
}

#[laravel::test]
async fn workflow_jobs_run_in_needs_waves(app: Application) -> laravel::Result<()> {
    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: BuildStatus::Queued,
    })
    .await?;

    let workflow = definition::parse(".kiln/workflows/ci.toml", CI_TOML).unwrap();
    let jobs = workflow.into_job_plans(true).unwrap();

    let processes = laravel::process::fake()
        .with("git clone *", "")
        .with("sh -c *", |_command: &laravel::process::Invocation| {
            laravel::process::result().output("ok\n")
        })
        .prevent_stray_processes();

    let run = app
        .workflow(BuildPipeline {
            build_id: build.id,
            commands: Vec::new(),
            jobs,
            runner_limit: 4,
            verbose_logs: true,
        })
        .await;

    run.assert_completed();

    let build = Build::find_or_fail(build.id).await?;

    assert_eq!(build.status, BuildStatus::Succeeded);

    processes.assert_ran_times("sh -c 'echo testing'", 1);

    let _ = processes;
    Ok(())
}

#[laravel::test]
async fn deploy_jobs_only_run_on_the_trunk(app: Application) -> laravel::Result<()> {
    let _ = app;

    let workflow = definition::parse(
        ".kiln/workflows/cd.toml",
        r#"
on = "push"

[jobs.ci]
steps = [{ run = "echo ci" }]

[jobs.deploy]
environment = "production"
steps = [{ run = "echo deploy" }]
"#,
    )
    .unwrap();

    // On a feature branch the deploy job is dropped entirely.
    let jobs = workflow.clone().into_job_plans(false).unwrap();

    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].name, "ci");

    // On the trunk the deploy job needs every CI job.
    let jobs = workflow.into_job_plans(true).unwrap();

    let deploy = jobs.iter().find(|job| job.name == "deploy").unwrap();

    assert!(deploy.deploy);
    assert_eq!(deploy.needs, vec!["ci".to_owned()]);

    let step = &deploy.steps[0];

    assert!(matches!(&step.kind, StepKind::Run(command) if command == "echo deploy"));

    Ok(())
}

const CD_YML: &str = r#"
on = "push"

[jobs.ci]
steps = [{ run = "echo ci" }]

[jobs.deploy]
environment = "production"
steps = [{ run = "echo deploy" }]
"#;

#[laravel::test]
async fn a_deploy_job_waits_for_a_persons_approval(app: Application) -> laravel::Result<()> {
    use app::models::{DeployApproval, User};

    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = User::first_where(User::email.eq("Taylor@example.com")).await?.unwrap();

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: BuildStatus::Queued,
    })
    .await?;

    let workflow = definition::parse(".kiln/workflows/cd.toml", CD_YML).unwrap();
    let jobs = workflow.into_job_plans(true).unwrap();

    let processes = laravel::process::fake()
        .with("git clone *", "")
        .with("sh -c *", |_command: &laravel::process::Invocation| {
            laravel::process::result().output("ok\n")
        })
        .prevent_stray_processes();

    let run = app
        .workflow(BuildPipeline {
            build_id: build.id,
            commands: Vec::new(),
            jobs,
            runner_limit: 4,
            verbose_logs: true,
        })
        .await;

    // The CI job ran; the deploy job is suspended at the approval gate.
    let token = format!("builds.{}.deploy.deploy", build.id);

    run.assert_waiting_for(&token);

    let approval =
        DeployApproval::first_where(DeployApproval::build_id.eq(build.id) & DeployApproval::job.eq("deploy"))
            .await?
            .unwrap();

    assert_eq!(approval.decision, "pending");
    assert!(approval.user_id.is_none());

    // A person approves, and the run completes. (The HTTP approval route is
    // covered separately below; resuming through it from inside the test's
    // own run handle deadlocks on the queue.)
    run.resume(token.clone(), "approved".to_owned())
        .await
        .assert_completed();

    let _ = &owner;

    let build = Build::find_or_fail(build.id).await?;

    assert_eq!(build.status, BuildStatus::Succeeded);

    processes.assert_ran_times("sh -c 'echo deploy'", 1);

    let _ = processes;
    Ok(())
}

#[laravel::test]
async fn a_rejected_deploy_fails_the_build(app: Application) -> laravel::Result<()> {
    use app::models::User;

    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = User::first_where(User::email.eq("Taylor@example.com")).await?.unwrap();

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: BuildStatus::Queued,
    })
    .await?;

    let workflow = definition::parse(".kiln/workflows/cd.toml", CD_YML).unwrap();
    let jobs = workflow.into_job_plans(true).unwrap();

    let processes = laravel::process::fake()
        .with("git clone *", "")
        .with("sh -c *", |_command: &laravel::process::Invocation| {
            laravel::process::result().output("ok\n")
        })
        .prevent_stray_processes();

    let run = app
        .workflow(BuildPipeline {
            build_id: build.id,
            commands: Vec::new(),
            jobs,
            runner_limit: 4,
            verbose_logs: true,
        })
        .await;

    let token = format!("builds.{}.deploy.deploy", build.id);

    run.assert_waiting_for(&token);

    run.resume(token.clone(), "rejected:not today".to_owned())
        .await
        .assert_failed();

    let _ = &owner;

    let build = Build::find_or_fail(build.id).await?;

    assert_eq!(build.status, BuildStatus::Failed);

    processes.assert_not_ran("sh -c 'echo deploy'");

    let _ = processes;
    Ok(())
}

#[laravel::test]
async fn the_approval_route_records_who_decided_and_when(app: Application) -> laravel::Result<()> {
    use app::models::{DeployApproval, User};

    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = User::first_where(User::email.eq("Taylor@example.com")).await?.unwrap();

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: BuildStatus::Running,
    })
    .await?;

    create!(DeployApproval {
        build: &build,
        job: "deploy".to_owned(),
        decision: "pending",
    })
    .await?;

    // A writer approves; with no run waiting, the resume reports NotFound
    // and the route says so, but the decision is still recorded.
    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&owner)
        .form([("job", "deploy"), ("decision", "approved")])
        .await
        .assert_status(409);

    let approval =
        DeployApproval::first_where(DeployApproval::build_id.eq(build.id) & DeployApproval::job.eq("deploy"))
            .await?
            .unwrap();

    assert_eq!(approval.decision, "approved");
    assert_eq!(approval.user_id, Some(owner.id));
    assert!(approval.decided_at.is_some());

    // Someone without the write role cannot decide.
    let stranger = create!(User {
        name: "Mallory".to_owned(),
        email: "mallory@example.com".to_owned(),
        password: "password",
    })
    .await?;

    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&stranger)
        .form([("job", "deploy"), ("decision", "approved")])
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn workflow_files_count_as_ci(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    // The seed ships build commands; take them away so only workflows
    // can count as CI.
    let mut repository = repository;
    laravel::model::update!(repository {
        commands: laravel::db::Json(Vec::new())
    })
    .await?;

    // Without build commands or workflows, the repository warns that
    // change requests here cannot land.
    // Inertia pages carry props as JSON, so the assertion reads the prop.
    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""has_ci":false"#);

    // Declaring a workflow on the trunk is CI.
    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""has_ci":true"#);

    Ok(())
}
