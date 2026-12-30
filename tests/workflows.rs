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
async fn the_workflow_language_grows_strictly(app: Application) -> laravel::Result<()> {
    let _ = app;

    // A schedule carries its cron, and the cron must parse.
    let nightly = definition::parse(
        ".kiln/workflows/nightly.toml",
        r#"name = "nightly"
on = { schedule = { cron = "0 3 * * *" }, manual = {} }

[jobs.sweep]
steps = [{ run = "echo sweeping" }]
"#,
    )
    .unwrap();

    assert_eq!(nightly.schedules(), vec!["0 3 * * *".to_owned()]);
    assert!(nightly.manual());
    assert!(!nightly.trigger.fires_on("main"), "a schedule never fires on a push");

    let no_cron = definition::parse(
        ".kiln/workflows/nightly.toml",
        r#"on = "schedule"

[jobs.sweep]
steps = [{ run = "echo sweeping" }]
"#,
    )
    .unwrap_err()
    .to_string();
    assert!(no_cron.contains("cron"), "the error names the fix: {no_cron}");

    let bad_cron = definition::parse(
        ".kiln/workflows/nightly.toml",
        r#"on = { schedule = { cron = "not a cron" } }

[jobs.sweep]
steps = [{ run = "echo sweeping" }]
"#,
    )
    .unwrap_err()
    .to_string();
    assert!(bad_cron.contains("doesn't parse"), "{bad_cron}");

    let unknown_trigger = definition::parse(
        ".kiln/workflows/nightly.toml",
        r#"on = ["push", "pus"]

[jobs.build]
steps = [{ run = "echo hi" }]
"#,
    )
    .unwrap_err()
    .to_string();
    assert!(unknown_trigger.contains("unknown trigger"), "{unknown_trigger}");

    // Manual inputs: declared, typed, and self-consistent.
    let inputs = definition::parse(
        ".kiln/workflows/deploy.toml",
        r#"name = "deploy"
on = "manual"

[inputs.environment]
type = "choice"
default = "staging"
choices = ["staging", "production"]

[inputs.count]
type = "number"
default = 3

[jobs.build]
steps = [{ run = "echo deploying" }]
"#,
    )
    .unwrap();

    assert_eq!(inputs.inputs.len(), 2);
    assert!(inputs.manual());

    let bad_type = definition::parse(
        ".kiln/workflows/deploy.toml",
        r#"on = "manual"

[inputs.environment]
type = "planet"
choices = ["earth"]

[jobs.build]
steps = [{ run = "echo deploying" }]
"#,
    )
    .unwrap_err()
    .to_string();
    assert!(bad_type.contains("unknown type"), "{bad_type}");

    let choiceless = definition::parse(
        ".kiln/workflows/deploy.toml",
        r#"on = "manual"

[inputs.environment]
type = "choice"

[jobs.build]
steps = [{ run = "echo deploying" }]
"#,
    )
    .unwrap_err()
    .to_string();
    assert!(choiceless.contains("non-empty `choices`"), "{choiceless}");

    let mismatched_default = definition::parse(
        ".kiln/workflows/deploy.toml",
        r#"on = "manual"

[inputs.count]
type = "number"
default = "three"

[jobs.build]
steps = [{ run = "echo deploying" }]
"#,
    )
    .unwrap_err()
    .to_string();
    assert!(mismatched_default.contains("doesn't match"), "{mismatched_default}");

    // The person step: a message is required, the role is checked, and the
    // role defaults to write.
    let person = definition::parse(
        ".kiln/workflows/ci.toml",
        r#"on = "push"

[jobs.build]
steps = [
    { run = "echo first" },
    { uses = "kiln/person", with = { message = "is this right?" } },
    { run = "echo second" },
]
"#,
    )
    .unwrap();

    let plans = person.clone().into_job_plans(true).unwrap();

    assert!(matches!(&plans[0].steps[1].kind, definition::StepKind::Person { role, .. } if role == "write"));

    // The step's shape is checked when the plan is built, the way the
    // agent's prompt is.
    let no_message = definition::parse(
        ".kiln/workflows/ci.toml",
        r#"on = "push"

[jobs.build]
steps = [{ uses = "kiln/person" }]
"#,
    )
    .unwrap()
    .into_job_plans(true)
    .unwrap_err()
    .to_string();
    assert!(no_message.contains("`with: message`"), "{no_message}");

    let bad_role = definition::parse(
        ".kiln/workflows/ci.toml",
        r#"on = "push"

[jobs.build]
steps = [{ uses = "kiln/person", with = { message = "hm", role = "owner" } }]
"#,
    )
    .unwrap()
    .into_job_plans(true)
    .unwrap_err()
    .to_string();
    assert!(bad_role.contains("read, write, or admin"), "{bad_role}");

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
        branches: Vec::new(),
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
        branches: Vec::new(),
    })
    .await;

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .get()
        .await?;

    let build = builds
        .iter()
        .find(|build| build.workflow_path.as_deref() == Some(".kiln/workflows/bad.toml"))
        .unwrap();

    assert_eq!(build.status, BuildStatus::Failed);

    let step = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq("load workflow"))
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
        trigger: "push".to_owned(),
        inputs: None,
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
            inputs: None,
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
async fn deploy_jobs_only_run_on_the_default_branch(app: Application) -> laravel::Result<()> {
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

    // On the default branch the deploy job needs every CI job.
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
        trigger: "push".to_owned(),
        inputs: None,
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
            inputs: None,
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
        trigger: "push".to_owned(),
        inputs: None,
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
            inputs: None,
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
        trigger: "push".to_owned(),
        inputs: None,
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

    // Declaring a workflow on the default branch is CI.
    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""has_ci":true"#);

    Ok(())
}

#[laravel::test]
async fn a_person_step_blocks_the_run_until_someone_decides(app: Application) -> laravel::Result<()> {
    let (repository, author, _change_request) = seed_with_change_request(&app).await?;

    common::seed_branch_with_files(
        &repository,
        &_change_request.head_branch,
        &[(
            ".kiln/workflows/ci.toml",
            r#"name = "CI"
on = "change_request"

[jobs.build]
steps = [
    { run = "echo first" },
    { uses = "kiln/person", with = { message = "is this change right?" } },
    { run = "echo second" },
]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&_change_request.head_branch))
        .first_or_fail()
        .await?;

    // The run waits at the gate: the first step ran, the gate is open, and
    // the second step hasn't.
    let first = step_of(build.id, "build / echo first").await?;
    assert_eq!(first.status, StepStatus::Succeeded);

    let gate = step_of(build.id, "build / kiln/person").await?;
    assert_eq!(gate.status, StepStatus::Running);

    let second = step_of(build.id, "build / echo second").await?;
    assert_eq!(second.status, StepStatus::Pending);

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Running);

    // A member with write access decides; the gate carries the default.
    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&author)
        .form([("job", "build / kiln/person"), ("decision", "approved")])
        .await
        .assert_redirect();

    // The run finishes: the gate passed and the second step ran.
    let build = Build::find_or_fail(build.id).await?;

    let all = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .get()
        .await?;

    for s in &all {
        eprintln!("STEP {} {:?} {:?}", s.name, s.status, s.output);
    }

    eprintln!("BUILD {:?}", build.status);
    let _ = &all;

    assert_eq!(build.status, BuildStatus::Succeeded);

    let gate = step_of(build.id, "build / kiln/person").await?;
    assert_eq!(gate.status, StepStatus::Succeeded);

    let second = step_of(build.id, "build / echo second").await?;
    assert_eq!(second.status, StepStatus::Succeeded);

    Ok(())
}

/// One build step by name.
async fn step_of(build_id: u64, name: &str) -> laravel::Result<BuildStep> {
    BuildStep::query()
        .filter(BuildStep::build_id.eq(build_id) & BuildStep::name.eq(name))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_rejected_person_step_fails_the_run_with_its_reason(app: Application) -> laravel::Result<()> {
    let (repository, author, _change_request) = seed_with_change_request(&app).await?;

    common::seed_branch_with_files(
        &repository,
        &_change_request.head_branch,
        &[(
            ".kiln/workflows/ci.toml",
            r#"name = "CI"
on = "change_request"

[jobs.build]
steps = [
    { run = "echo first" },
    { uses = "kiln/person", with = { message = "is this change right?" } },
    { run = "echo second" },
]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&_change_request.head_branch))
        .first_or_fail()
        .await?;

    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&author)
        .form([
            ("job", "build / kiln/person"),
            ("decision", "rejected"),
            ("reason", "the output is wrong"),
        ])
        .await
        .assert_redirect();

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Failed);

    let gate = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq("build / kiln/person"))
        .first_or_fail()
        .await?;

    assert_eq!(gate.status, StepStatus::Failed);
    assert_eq!(gate.output.as_deref(), Some("rejected:the output is wrong"));

    // The second step never ran.
    let second = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq("build / echo second"))
        .first_or_fail()
        .await?;

    assert_eq!(second.status, StepStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn a_person_gate_asks_the_role_it_names(app: Application) -> laravel::Result<()> {
    let (repository, author, _change_request) = seed_with_change_request(&app).await?;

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

    common::seed_branch_with_files(
        &repository,
        &_change_request.head_branch,
        &[(
            ".kiln/workflows/ci.toml",
            r#"name = "CI"
on = "change_request"

[jobs.build]
steps = [{ uses = "kiln/person", with = { message = "read this", role = "read" } }]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&_change_request.head_branch))
        .first_or_fail()
        .await?;

    // A read-role member decides a read-role gate.
    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&reader)
        .form([("job", "build / kiln/person"), ("decision", "approved")])
        .await
        .assert_redirect();

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Succeeded);

    let _ = author;

    Ok(())
}

#[laravel::test]
async fn a_scheduled_workflow_fires_on_its_cron(_app: Application) -> laravel::Result<()> {
    use laravel::time::ToSpan;

    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    // The schedule lives on the default branch: scheduled work runs the default branch.
    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/nightly.toml",
            r#"name = "nightly"
on = { schedule = { cron = "* * * * *" } }

[jobs.sweep]
steps = [{ run = "echo sweeping" }]
"#,
        )],
    )
    .await?;

    // First sighting: the counting starts now, and nothing fires yet.
    app::jobs::fire_due_workflows().await?;

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .count()
        .await?;

    assert_eq!(builds, 0, "the first sighting only starts the count");

    // The tick passed: an every-minute cron noticed two minutes ago is due.
    let mut schedule = app::models::WorkflowSchedule::query()
        .filter(app::models::WorkflowSchedule::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    laravel::model::update!(schedule {
        last_fired_at: laravel::now().minus(2.minutes()).timestamp(),
    })
    .await?;

    app::jobs::fire_due_workflows().await?;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    assert_eq!(build.branch, "main");
    assert_eq!(build.status, BuildStatus::Succeeded);

    let steps = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .order_by(BuildStep::id.asc())
        .get()
        .await?;

    let names: Vec<&str> = steps.iter().map(|step| step.name.as_str()).collect();

    assert!(
        names.contains(&"sweep / echo sweeping"),
        "the scheduled workflow's steps ran: {names:?}"
    );

    // The memory advanced: an immediate second tick doesn't repeat.
    app::jobs::fire_due_workflows().await?;

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .count()
        .await?;

    assert_eq!(builds, 1, "one firing per due tick");

    Ok(())
}

#[laravel::test]
async fn a_manual_run_takes_its_inputs_to_the_steps(app: Application) -> laravel::Result<()> {
    let (repository, author, _change_request) = seed_with_change_request(&app).await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/deploy.toml",
            r#"name = "deploy"
on = "manual"

[inputs.environment]
type = "string"
required = true

[inputs.count]
type = "number"
default = 2

[inputs.mode]
type = "choice"
choices = ["fast", "slow"]

[jobs.build]
steps = [{ run = "echo hello $INPUT_ENVIRONMENT from $INPUT_COUNT in $INPUT_MODE" }]
"#,
        )],
    )
    .await?;

    // A run by hand: the required input given, the default filled in.
    app.post(format!("/repositories/{}/workflow-runs", repository.id))
        .acting_as(&author)
        .form([
            ("workflow", ".kiln/workflows/deploy.toml"),
            ("inputs", r#"{ "environment": "staging", "mode": "fast" }"#),
        ])
        .await
        .assert_redirect();

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    assert_eq!(build.trigger, "manual");
    assert_eq!(build.status, BuildStatus::Succeeded);

    let step = BuildStep::query()
        .filter(
            BuildStep::build_id.eq(build.id)
                & BuildStep::name.eq("build / echo hello $INPUT_ENVIRONMENT from $INPUT_COUNT in $INPUT_MODE"),
        )
        .first_or_fail()
        .await?;

    assert_eq!(step.status, StepStatus::Succeeded);
    assert_eq!(step.output.as_deref(), Some("hello staging from 2 in fast\n"));

    Ok(())
}

#[laravel::test]
async fn a_manual_run_refuses_an_input_mistake_with_its_reason(app: Application) -> laravel::Result<()> {
    let (repository, author, _change_request) = seed_with_change_request(&app).await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/deploy.toml",
            r#"name = "deploy"
on = "manual"

[inputs.environment]
type = "string"
required = true

[inputs.mode]
type = "choice"
choices = ["fast", "slow"]

[jobs.build]
steps = [{ run = "echo hi" }]
"#,
        )],
    )
    .await?;

    let route = format!("/repositories/{}/workflow-runs", repository.id);

    // The required input is missing.
    app.post(&route)
        .acting_as(&author)
        .form([("workflow", ".kiln/workflows/deploy.toml"), ("inputs", "{}")])
        .await
        .assert_status(409);

    // An input the file doesn't declare.
    app.post(&route)
        .acting_as(&author)
        .form([
            ("workflow", ".kiln/workflows/deploy.toml"),
            ("inputs", r#"{ "environment": "staging", "surprise": true }"#),
        ])
        .await
        .assert_status(409);

    // A choice outside its choices.
    app.post(&route)
        .acting_as(&author)
        .form([
            ("workflow", ".kiln/workflows/deploy.toml"),
            ("inputs", r#"{ "environment": "staging", "mode": "medium" }"#),
        ])
        .await
        .assert_status(409);

    // A number where a string belongs.
    app.post(&route)
        .acting_as(&author)
        .form([
            ("workflow", ".kiln/workflows/deploy.toml"),
            ("inputs", r#"{ "environment": 7 }"#),
        ])
        .await
        .assert_status(409);

    // A workflow that doesn't run by hand.
    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            r#"on = "push"

[jobs.build]
steps = [{ run = "echo hi" }]
"#,
        )],
    )
    .await?;

    app.post(&route)
        .acting_as(&author)
        .form([("workflow", ".kiln/workflows/ci.toml"), ("inputs", "{}")])
        .await
        .assert_status(409);

    // A workflow that doesn't exist.
    app.post(&route)
        .acting_as(&author)
        .form([("workflow", ".kiln/workflows/ghost.toml"), ("inputs", "{}")])
        .await
        .assert_status(409);

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .count()
        .await?;

    assert_eq!(builds, 0, "a refused run never fires");

    Ok(())
}

#[laravel::test]
async fn the_dogfood_workflow_survives_the_strict_parser(app: Application) -> laravel::Result<()> {
    let _ = app;

    let text = std::fs::read_to_string(".kiln/workflows/ci.toml").unwrap();

    let workflow = definition::parse(".kiln/workflows/ci.toml", &text).unwrap();

    assert!(workflow.trigger.fires_on("main"));
    assert!(workflow.trigger.fires_on("change/1"));

    let plans = workflow.into_job_plans(true).unwrap();

    let mut names: Vec<&str> = plans.iter().map(|plan| plan.name.as_str()).collect();

    names.sort_unstable();

    assert_eq!(names, vec!["clippy", "fmt", "frontend", "test"]);

    // The test job runs the suite the way the house runs it: serially.
    let test_job = plans.iter().find(|plan| plan.name == "test").unwrap();

    assert!(
        matches!(&test_job.steps[0].kind, definition::StepKind::Run(command) if command.contains("--test-threads=1")),
        "the suite runs serially in the dogfood workflow"
    );

    Ok(())
}

#[laravel::test]
async fn a_deploy_against_its_environment_records_what_is_live(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    // The target: a production environment whose variables the deploy's
    // steps receive, stored encrypted.
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "production"),
            ("variables", "DEPLOY_HOST=target.example\nDEPLOY_TOKEN=secret"),
        ])
        .await
        .assert_redirect();

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/deploy.toml",
            r#"name = "deploy"
on = "push"

[jobs.build]
steps = [{ run = "echo building" }]

[jobs.deploy]
environment = "production"
steps = [{ run = "echo deploying to $ENV_DEPLOY_HOST with $ENV_DEPLOY_TOKEN" }]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    // The run waits at the production gate.
    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Running);

    // The owner approves; the deploy runs with its environment's variables,
    // and what went live goes on the record.
    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&owner)
        .form([("job", "deploy"), ("decision", "approved")])
        .await
        .assert_redirect();

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Succeeded);

    let deployment = app::models::Deployment::query()
        .filter(app::models::Deployment::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    assert_eq!(deployment.environment, "production");
    assert_eq!(deployment.sha, build.sha);
    assert_eq!(deployment.user_id, Some(owner.id));

    let step = BuildStep::query()
        .filter(
            BuildStep::build_id.eq(build.id)
                & BuildStep::name.eq("deploy / echo deploying to $ENV_DEPLOY_HOST with $ENV_DEPLOY_TOKEN"),
        )
        .first_or_fail()
        .await?;

    assert_eq!(step.status, StepStatus::Succeeded);
    assert_eq!(
        step.output.as_deref(),
        Some("deploying to target.example with [redacted]\n")
    );
    assert!(
        !step.output.unwrap_or_default().contains("secret"),
        "the environment token is masked in the log"
    );

    // The repository page answers what is live where: the deployment with
    // its environment and the approver, and never the variables' values.
    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""deployments":[{"id":"#)
        .assert_see(r#""environment":"production""#)
        .assert_see(&format!(r#""user_id":{}"#, owner.id))
        .assert_dont_see("secret");

    Ok(())
}

#[laravel::test]
async fn a_push_starts_one_run_per_workflow(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            (
                ".kiln/workflows/a.toml",
                "name = \"A\"\non = [\"push\"]\n\n[jobs.build]\nsteps = [{ run = \"echo a\" }]\n",
            ),
            (
                ".kiln/workflows/b.toml",
                "name = \"B\"\non = [\"push\"]\n\n[jobs.build]\nsteps = [{ run = \"echo b\" }]\n",
            ),
        ],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .order_by(Build::id.asc())
        .get()
        .await?;

    assert_eq!(builds.len(), 2, "one run per workflow");

    let paths: Vec<&str> = builds
        .iter()
        .filter_map(|build| build.workflow_path.as_deref())
        .collect();

    assert!(paths.contains(&".kiln/workflows/a.toml"));
    assert!(paths.contains(&".kiln/workflows/b.toml"));

    for build in &builds {
        assert_eq!(build.status, BuildStatus::Succeeded);

        let step = BuildStep::query()
            .filter(BuildStep::build_id.eq(build.id))
            .order_by(BuildStep::id.asc())
            .get()
            .await?;

        assert!(
            step.iter()
                .any(|step| step.name.contains("echo a") || step.name.contains("echo b")),
            "the run's own workflow ran"
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_manual_run_fires_only_the_selected_workflow(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            (
                ".kiln/workflows/a.toml",
                "name = \"A\"\non = [\"manual\"]\n\n[jobs.build]\nsteps = [{ run = \"echo a\" }]\n",
            ),
            (
                ".kiln/workflows/b.toml",
                "name = \"B\"\non = [\"manual\"]\n\n[jobs.build]\nsteps = [{ run = \"echo b\" }]\n",
            ),
        ],
    )
    .await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/workflow-runs", repository.id))
        .acting_as(&owner)
        .form([("workflow", ".kiln/workflows/a.toml"), ("inputs", "{}")])
        .await
        .assert_redirect();

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .get()
        .await?;

    assert_eq!(builds.len(), 1, "the selected workflow is the only run");
    assert_eq!(builds[0].workflow_path.as_deref(), Some(".kiln/workflows/a.toml"));

    Ok(())
}

#[laravel::test]
async fn a_broken_workflow_fails_its_own_run_and_leaves_the_others(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            (
                ".kiln/workflows/good.toml",
                "name = \"Good\"\non = [\"push\"]\n\n[jobs.build]\nsteps = [{ run = \"echo good\" }]\n",
            ),
            (".kiln/workflows/bad.toml", "this is not toml = ["),
        ],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .get()
        .await?;

    assert_eq!(builds.len(), 2);

    let good = builds
        .iter()
        .find(|build| build.workflow_path.as_deref() == Some(".kiln/workflows/good.toml"))
        .unwrap();
    let bad = builds
        .iter()
        .find(|build| build.workflow_path.as_deref() == Some(".kiln/workflows/bad.toml"))
        .unwrap();

    assert_eq!(good.status, BuildStatus::Succeeded);
    assert_eq!(bad.status, BuildStatus::Failed);

    let step = BuildStep::query()
        .filter(BuildStep::build_id.eq(bad.id))
        .first_or_fail()
        .await?;
    assert_eq!(step.status, StepStatus::Failed);
    assert!(step.output.unwrap_or_default().contains("bad.toml"));

    Ok(())
}

#[laravel::test]
async fn a_rerun_stays_with_its_workflow(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            "name = \"CI\"\non = [\"push\"]\n\n[jobs.build]\nsteps = [{ run = \"echo ci\" }]\n",
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let first = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/builds/{}/re-runs", first.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .get()
        .await?;

    assert_eq!(builds.len(), 2);
    assert!(
        builds
            .iter()
            .all(|build| build.workflow_path.as_deref() == Some(".kiln/workflows/ci.toml"))
    );

    Ok(())
}

#[laravel::test]
async fn a_job_can_need_a_person_gated_job(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            r#"name = "CI"
on = "push"

[jobs.gate]
steps = [{ uses = "kiln/person", with = { message = "ready?" } }]

[jobs.after]
needs = ["gate"]
steps = [{ run = "echo after" }]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    let gate = step_of(build.id, "gate / kiln/person").await?;
    assert_eq!(gate.status, StepStatus::Running);

    let after = step_of(build.id, "after / echo after").await?;
    assert_eq!(after.status, StepStatus::Pending, "the dependent job waits");

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/builds/{}/deploy-approvals", build.id))
        .acting_as(&owner)
        .form([("job", "gate / kiln/person"), ("decision", "approved")])
        .await
        .assert_redirect();

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Succeeded);

    let after = step_of(build.id, "after / echo after").await?;
    assert_eq!(after.status, StepStatus::Succeeded);

    Ok(())
}

#[laravel::test]
async fn a_job_passes_outputs_and_keeps_artifacts(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            r#"name = "CI"
on = "push"

[jobs.build]
outputs = { version = "VERSION" }
artifacts = ["VERSION", "dist"]
steps = [
    { run = "printf '1.2.3\n' > VERSION" },
    { run = "mkdir -p dist && echo app > dist/app.txt" },
]

[jobs.publish]
needs = ["build"]
steps = [{ run = "echo version=$NEEDS_BUILD_VERSION" }]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    assert_eq!(build.status, BuildStatus::Succeeded);

    let output = app::models::BuildOutput::query()
        .filter(
            app::models::BuildOutput::build_id.eq(build.id)
                & app::models::BuildOutput::job.eq("build")
                & app::models::BuildOutput::name.eq("version"),
        )
        .first_or_fail()
        .await?;

    assert_eq!(output.value, "1.2.3");

    let publish = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::name.eq("publish / echo version=$NEEDS_BUILD_VERSION"))
        .first_or_fail()
        .await?;

    assert_eq!(publish.status, StepStatus::Succeeded);
    assert_eq!(publish.output.as_deref(), Some("version=1.2.3\n"));

    let artifacts = app::models::BuildArtifact::query()
        .filter(app::models::BuildArtifact::build_id.eq(build.id))
        .get()
        .await?;

    let paths: Vec<&str> = artifacts.iter().map(|artifact| artifact.path.as_str()).collect();
    assert!(paths.contains(&"VERSION"));
    assert!(paths.contains(&"dist/app.txt"));

    let owner = repository.user().first_or_fail().await?;

    app.get(format!("/builds/{}", build.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("VERSION")
        .assert_see("version=1.2.3");

    let version = artifacts.iter().find(|artifact| artifact.path == "VERSION").unwrap();

    app.get(format!("/builds/{}/artifacts/{}", build.id, version.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_job_can_declare_a_timeout(_app: Application) -> laravel::Result<()> {
    let workflow = definition::parse(
        ".kiln/workflows/ci.toml",
        r#"name = "CI"
on = "push"

[jobs.build]
timeout_minutes = 5
steps = [{ run = "echo hi" }]
"#,
    )?;

    let plan = workflow.into_job_plans(true)?;
    assert_eq!(plan[0].timeout_minutes, Some(5));

    Ok(())
}

#[laravel::test]
async fn a_workflow_can_name_a_concurrency_group(_app: Application) -> laravel::Result<()> {
    let workflow = definition::parse(
        ".kiln/workflows/ci.toml",
        r#"name = "CI"
concurrency = "deploy-production"
on = "push"

[jobs.build]
steps = [{ run = "echo hi" }]
"#,
    )?;

    assert_eq!(workflow.concurrency().as_deref(), Some("deploy-production"));

    Ok(())
}

#[laravel::test]
async fn a_plain_job_can_use_an_environment_and_mark_a_secret(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "staging"),
            ("variables", "secret:CUSTOM=hidden\nVISIBLE=shown"),
        ])
        .await
        .assert_redirect();

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            r#"name = "CI"
on = "push"

[jobs.build]
environment_vars = "staging"
steps = [{ run = "echo custom=$ENV_CUSTOM visible=$ENV_VISIBLE" }]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    assert_eq!(build.status, BuildStatus::Succeeded);

    let step = BuildStep::query()
        .filter(
            BuildStep::build_id.eq(build.id)
                & BuildStep::name.eq("build / echo custom=$ENV_CUSTOM visible=$ENV_VISIBLE"),
        )
        .first_or_fail()
        .await?;

    let output = step.output.unwrap_or_default();

    assert!(output.contains("custom=[redacted]"), "output: {output}");
    assert!(output.contains("visible=shown"), "output: {output}");
    assert!(!output.contains("hidden"), "output: {output}");

    Ok(())
}

/// T5 (contract, producer job_envs, consumer job step child processes): the
/// variables of a named environment reach only the child processes of the
/// job that names it — a sibling job's steps see none of them, and no stored
/// log row of the run carries a secret value.
#[laravel::test]
async fn environment_values_reach_only_the_steps_of_the_job_that_names_the_environment(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    // One environment holding a plain value and a secret value.
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "staging"),
            ("variables", "secret:CUSTOM=hidden-value-1234\nVISIBLE=shown"),
        ])
        .await
        .assert_redirect();

    // Two jobs: one names the environment, the sibling names none.
    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            r#"name = "CI"
on = "push"

[jobs.build]
environment_vars = "staging"
steps = [{ run = "echo custom=$ENV_CUSTOM visible=$ENV_VISIBLE" }]

[jobs.audit]
needs = ["build"]
steps = [{ run = "echo other-sees=[$ENV_CUSTOM][$ENV_VISIBLE]" }]
"#,
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;

    assert_eq!(build.status, BuildStatus::Succeeded);

    let steps = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .get()
        .await?;

    // The job that names the environment: its step's child process received
    // both values — the plain one verbatim, the secret echoed then masked.
    let named = steps
        .iter()
        .find(|step| step.name == "build / echo custom=$ENV_CUSTOM visible=$ENV_VISIBLE")
        .expect("the build job's step ran");
    let named_output = named.output.clone().unwrap_or_default();

    assert!(
        named_output.contains("visible=shown"),
        "the named job's step saw its ENV_* value: {named_output}"
    );
    assert!(
        named_output.contains("custom=[redacted]"),
        "the named job's step received the secret value, masked in the log: {named_output}"
    );

    // The sibling job names no environment: its child process saw none of the
    // values, so the brackets echo empty — not even a masked form.
    let sibling = steps
        .iter()
        .find(|step| step.name == "audit / echo other-sees=[$ENV_CUSTOM][$ENV_VISIBLE]")
        .expect("the audit job's step ran");

    assert_eq!(
        sibling.output.as_deref(),
        Some("other-sees=[][]\n"),
        "the sibling job's steps received none of the environment's values: {:?}",
        sibling.output
    );

    // No stored log row of the run carries the raw secret value.
    for step in &steps {
        let output = step.output.clone().unwrap_or_default();
        assert!(
            !output.contains("hidden-value-1234"),
            "a raw secret value leaked into the stored log of step {}: {output}",
            step.name
        );
    }

    Ok(())
}

#[laravel::test]
async fn an_agent_step_can_name_its_model(_app: Application) -> laravel::Result<()> {
    let workflow = definition::parse(
        ".kiln/workflows/ci.toml",
        r#"name = "CI"
on = "push"

[jobs.review]
steps = [{ uses = "kiln/agent", with = { prompt = "look", model = "claude-test" } }]
"#,
    )?;

    let plans = workflow.into_job_plans(true)?;

    match &plans[0].steps[0].kind {
        StepKind::Agent { model, .. } => assert_eq!(model.as_deref(), Some("claude-test")),
        other => panic!("expected an agent step, got {other:?}"),
    }

    Ok(())
}

#[laravel::test]
async fn a_push_to_an_arbitrary_branch_fires_only_the_workflows_whose_branches_filter_matches(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    // Two workflows on the pushed branch: one scoped to this branch, one to main.
    common::seed_branch_with_files(
        &repository,
        "feature/x",
        &[
            (
                ".kiln/workflows/here.toml",
                "name = \"here\"\non = { push = { branches = [\"feature/x\"] } }\n\n[jobs.build]\nsteps = [{ run = \"echo here\" }]\n",
            ),
            (
                ".kiln/workflows/mainonly.toml",
                "name = \"mainonly\"\non = { push = { branches = [\"main\"] } }\n\n[jobs.build]\nsteps = [{ run = \"echo mainonly\" }]\n",
            ),
        ],
    )
    .await?;

    // A push to feature/x: only the pushed branch fires, and only the
    // workflow whose branches filter names it.
    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: vec!["feature/x".to_owned()],
    })
    .await;

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .get()
        .await?;

    let on_feature = builds.iter().filter(|b| b.branch == "feature/x").collect::<Vec<_>>();
    assert!(
        on_feature
            .iter()
            .any(|b| b.workflow_path.as_deref() == Some(".kiln/workflows/here.toml")),
        "the matching workflow fired on the pushed branch: {on_feature:?}"
    );
    assert!(
        !on_feature
            .iter()
            .any(|b| b.workflow_path.as_deref() == Some(".kiln/workflows/mainonly.toml")),
        "the main-scoped workflow did not fire on feature/x"
    );

    // The push did not fire anything on an unrelated branch.
    assert!(
        !builds.iter().any(|b| b.branch == "main"),
        "no run fired on the default branch for a feature/x push"
    );

    Ok(())
}

#[laravel::test]
async fn a_non_change_prefixed_cr_branch_fires_the_change_request_workflow(app: Application) -> laravel::Result<()> {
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

    // A change request whose head branch does not start with change/.
    common::seed_branch_with_files(
        &repository,
        "feature/cr",
        &[(
            ".kiln/workflows/ci.toml",
            "name = \"CI\"\non = [\"change_request\"]\n\n[jobs.build]\nsteps = [{ run = \"echo ci\" }]\n",
        )],
    )
    .await?;

    app.post(format!("/repositories/{}/branch-change-requests", repository.id))
        .acting_as(&author)
        .form([("branch", "feature/cr"), ("title", "Non-prefixed head")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();
    assert_eq!(change_request.head_branch, "feature/cr");

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: vec!["feature/cr".to_owned()],
    })
    .await;

    let build = Build::query()
        .filter(
            Build::repository_id.eq(repository.id)
                & Build::branch.eq("feature/cr")
                & Build::trigger.eq("change_request"),
        )
        .first()
        .await?;

    assert!(
        build.is_some(),
        "the change_request trigger fired for a non-change/ head branch"
    );

    Ok(())
}

#[laravel::test]
async fn a_manual_run_can_target_a_chosen_branch(app: Application) -> laravel::Result<()> {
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

    common::seed_branch_with_files(
        &repository,
        "feature/x",
        &[(
            ".kiln/workflows/manual.toml",
            "name = \"manual\"\non = [\"manual\"]\n\n[jobs.build]\nsteps = [{ run = \"echo on branch\" }]\n",
        )],
    )
    .await?;

    app.post(format!("/repositories/{}/workflow-runs", repository.id))
        .acting_as(&author)
        .form([("workflow", ".kiln/workflows/manual.toml"), ("branch", "feature/x")])
        .await
        .assert_redirect();

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq("feature/x") & Build::trigger.eq("manual"))
        .first_or_fail()
        .await?;

    assert_eq!(build.workflow_path.as_deref(), Some(".kiln/workflows/manual.toml"));
    assert_eq!(build.status, BuildStatus::Succeeded);

    // A manual run on a branch that does not exist is refused.
    app.post(format!("/repositories/{}/workflow-runs", repository.id))
        .acting_as(&author)
        .form([("workflow", ".kiln/workflows/manual.toml"), ("branch", "nope")])
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn workflow_page_shows_definition_last_run_and_only_its_runs(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            (".kiln/workflows/ci.toml", CI_TOML),
            (
                ".kiln/workflows/manual.toml",
                "name = \"manual\"\non = \"manual\"\n\n[jobs.build]\nsteps = [{ run = \"echo manual\" }]\n",
            ),
        ],
    )
    .await?;

    // A push fires the CI workflow, so it has one run; the manual one has none.
    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let response = app
        .get(format!(
            "/repositories/{}/workflows/.kiln/workflows/ci.toml",
            repository.id
        ))
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.component("Workflows/Show")
        .equals("path", ".kiln/workflows/ci.toml")
        .equals("workflow.name", "CI")
        .equals("definition.name", "CI")
        .has("definition.jobs.test")
        .has("definition.jobs.review")
        .has("runs.data");

    let props = &page.page().props;

    // The run list is filtered to this workflow's path.
    let runs = props
        .get("runs")
        .and_then(|value| value.get("data"))
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();

    assert_eq!(runs.len(), 1, "only this workflow's runs: {runs:?}");
    assert_eq!(
        runs[0].get("trigger").and_then(|trigger| trigger.as_str()),
        Some("push")
    );
    assert_eq!(
        runs[0].get("status").and_then(|status| status.as_str()),
        Some("succeeded")
    );

    assert!(
        props.get("last_run").is_some_and(|value| !value.is_null()),
        "the latest run shows with a link"
    );

    // The manual workflow's own page shows its empty run list.
    let response = app
        .get(format!(
            "/repositories/{}/workflows/.kiln/workflows/manual.toml",
            repository.id
        ))
        .acting_as(&owner)
        .await;

    let page = response.assert_inertia();

    page.component("Workflows/Show").equals("workflow.manual", true);

    let runs = page
        .page()
        .props
        .get("runs")
        .and_then(|value| value.get("data"))
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();

    assert!(runs.is_empty(), "the manual workflow has no runs yet");

    // An unknown path is a 404; a stranger cannot view the page.
    app.get(format!(
        "/repositories/{}/workflows/.kiln/workflows/nope.toml",
        repository.id
    ))
    .acting_as(&owner)
    .await
    .assert_status(404);

    let stranger = create!(app::models::User {
        name: "Mallory".to_owned(),
        email: "mallory@example.com".to_owned(),
        password: "password",
    })
    .await?;

    app.get(format!(
        "/repositories/{}/workflows/.kiln/workflows/ci.toml",
        repository.id
    ))
    .acting_as(&stranger)
    .await
    .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn workflow_page_names_the_file_when_the_workflow_is_broken(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/bad.toml",
            "on = \"push\"\n\n[jobs.build]\nsteps = \"nope\"",
        )],
    )
    .await?;

    let response = app
        .get(format!(
            "/repositories/{}/workflows/.kiln/workflows/bad.toml",
            repository.id
        ))
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.component("Workflows/Show");

    let props = &page.page().props;

    let error = props
        .get("parse_error")
        .and_then(|value| value.as_str())
        .unwrap_or_default();

    assert!(
        error.contains(".kiln/workflows/bad.toml"),
        "the parse error names the file: {error}"
    );

    assert!(
        props.get("definition").is_none_or(|value| value.is_null()),
        "no definition for a broken file"
    );

    let workflow_error = props
        .get("workflow")
        .and_then(|workflow| workflow.get("error"))
        .and_then(|error| error.as_str())
        .unwrap_or_default();

    assert!(
        workflow_error.contains(".kiln/workflows/bad.toml"),
        "the card summary carries the same loud error: {workflow_error}"
    );

    Ok(())
}

#[laravel::test]
async fn a_paused_workflow_skips_push_schedule_and_manual_until_resumed(app: Application) -> laravel::Result<()> {
    use laravel::time::ToSpan;

    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            (
                ".kiln/workflows/ci.toml",
                "name = \"CI\"\non = [\"push\", \"manual\"]\n\n[jobs.build]\nsteps = [{ run = \"echo ci\" }]\n",
            ),
            (
                ".kiln/workflows/nightly.toml",
                "name = \"nightly\"\non = { schedule = { cron = \"* * * * *\" } }\n\n[jobs.sweep]\nsteps = [{ run = \"echo sweep\" }]\n",
            ),
        ],
    )
    .await?;

    // Pause both workflows through the public endpoint.
    for path in [".kiln/workflows/ci.toml", ".kiln/workflows/nightly.toml"] {
        app.post(format!("/repositories/{}/workflows/pause", repository.id))
            .acting_as(&owner)
            .form([("path", path)])
            .await
            .assert_redirect();
    }

    assert!(
        app::models::WorkflowPause::is_paused(repository.id, ".kiln/workflows/ci.toml").await?,
        "the pause row persists"
    );

    // Push dispatch skips the paused workflow: no run for its path (the
    // legacy commands may still fire — they are not a workflow file).
    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let fired = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(".kiln/workflows/ci.toml"))
        .count()
        .await?;

    assert_eq!(fired, 0, "a paused workflow does not fire on push");

    // The schedule tick skips it too.
    app::jobs::fire_due_workflows().await?;

    let mut schedule = app::models::WorkflowSchedule::query()
        .filter(
            app::models::WorkflowSchedule::repository_id.eq(repository.id)
                & app::models::WorkflowSchedule::path.eq(".kiln/workflows/nightly.toml"),
        )
        .first_or_fail()
        .await?;

    laravel::model::update!(schedule {
        last_fired_at: laravel::now().minus(2.minutes()).timestamp(),
    })
    .await?;

    app::jobs::fire_due_workflows().await?;

    let fired = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(".kiln/workflows/nightly.toml"))
        .count()
        .await?;

    assert_eq!(fired, 0, "a paused schedule does not fire");

    // A manual run is refused with the explanation, not silently dropped.
    app.post(format!("/repositories/{}/workflow-runs", repository.id))
        .acting_as(&owner)
        .form([("workflow", ".kiln/workflows/ci.toml")])
        .await
        .assert_status(409);

    // Both pauses are on the record in the journey.
    let events = app::models::JourneyEvent::query()
        .filter(
            app::models::JourneyEvent::repository_id.eq(repository.id)
                & app::models::JourneyEvent::kind.eq("workflow.paused"),
        )
        .count()
        .await?;

    assert_eq!(events, 2, "each pause lands in the history");

    // The repository Workflows tab badges the paused workflow.
    let response = app
        .get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await;

    let page = response.assert_inertia();

    let workflows = page
        .page()
        .props
        .get("workflows")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();

    let ci = workflows
        .iter()
        .find(|workflow| workflow.get("path").and_then(|path| path.as_str()) == Some(".kiln/workflows/ci.toml"))
        .expect("the ci card is on the repo page");

    assert_eq!(ci.get("paused").and_then(|paused| paused.as_bool()), Some(true));

    // Resuming allows starts again.
    app.post(format!("/repositories/{}/workflows/resume", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    assert!(
        !app::models::WorkflowPause::is_paused(repository.id, ".kiln/workflows/ci.toml").await?,
        "the pause row is gone after resume"
    );

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(".kiln/workflows/ci.toml"))
        .first_or_fail()
        .await?;

    assert_eq!(build.status, BuildStatus::Succeeded, "push fires again after resume");

    app.post(format!("/repositories/{}/workflow-runs", repository.id))
        .acting_as(&owner)
        .form([("workflow", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    let manual = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::trigger.eq("manual"))
        .count()
        .await?;

    assert_eq!(manual, 1, "a manual run works after resume");

    // The nightly workflow is still paused; the resume is on the record.
    assert!(
        app::models::WorkflowPause::is_paused(repository.id, ".kiln/workflows/nightly.toml").await?,
        "the other pause row is untouched"
    );

    let events = app::models::JourneyEvent::query()
        .filter(
            app::models::JourneyEvent::repository_id.eq(repository.id)
                & app::models::JourneyEvent::kind.eq("workflow.resumed"),
        )
        .count()
        .await?;

    assert_eq!(events, 1, "the resume lands in the history");

    Ok(())
}

#[laravel::test]
async fn a_paused_change_request_workflow_is_skipped_on_the_requests_head(app: Application) -> laravel::Result<()> {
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

    // The workflow file lands on the default branch first, so the change
    // request's head (cut from it) carries it and the pause endpoint can name
    // it by path.
    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            "name = \"CI\"\non = [\"change_request\"]\n\n[jobs.build]\nsteps = [{ run = \"echo ci\" }]\n",
        )],
    )
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Add the feature")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/repositories/{}/workflows/pause", repository.id))
        .acting_as(&author)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: vec![change_request.head_branch.clone()],
    })
    .await;

    let fired = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(".kiln/workflows/ci.toml"))
        .count()
        .await?;

    assert_eq!(
        fired, 0,
        "a paused change_request workflow does not fire on the head branch"
    );

    // Unpaused, the same push fires it as a change request.
    app.post(format!("/repositories/{}/workflows/resume", repository.id))
        .acting_as(&author)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: vec![change_request.head_branch.clone()],
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(".kiln/workflows/ci.toml"))
        .first_or_fail()
        .await?;

    assert_eq!(build.trigger, "change_request");
    assert_eq!(build.status, BuildStatus::Succeeded);

    Ok(())
}

#[laravel::test]
async fn a_paused_workflow_refuses_a_rerun_until_resumed(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(".kiln/workflows/ci.toml"))
        .first_or_fail()
        .await?;

    app.post(format!("/repositories/{}/workflows/pause", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    // A re-run is a new manual start: refused while paused.
    app.post(format!("/builds/{}/re-runs", build.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    app.post(format!("/repositories/{}/workflows/resume", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    app.post(format!("/builds/{}/re-runs", build.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let runs = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(".kiln/workflows/ci.toml"))
        .count()
        .await?;

    assert_eq!(runs, 2, "the re-run starts after resume");

    Ok(())
}

#[laravel::test]
async fn pausing_requires_write_and_a_real_workflow_path(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    common::seed_branch_with_files(&repository, "main", &[(".kiln/workflows/ci.toml", CI_TOML)]).await?;

    let reader = create!(app::models::User {
        name: "Rita".to_owned(),
        email: "rita@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: reader.id,
        role: app::models::Role::Read,
    })
    .await?;

    // A read-only member cannot pause.
    app.post(format!("/repositories/{}/workflows/pause", repository.id))
        .acting_as(&reader)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_status(403);

    // A path that isn't a workflow file on the default branch is refused.
    app.post(format!("/repositories/{}/workflows/pause", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/nope.toml")])
        .await
        .assert_status(409);

    // The owner pauses: the row records who and when.
    app.post(format!("/repositories/{}/workflows/pause", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    let pause = app::models::WorkflowPause::query()
        .filter(
            app::models::WorkflowPause::repository_id.eq(repository.id)
                & app::models::WorkflowPause::path.eq(".kiln/workflows/ci.toml"),
        )
        .first_or_fail()
        .await?;

    assert_eq!(pause.paused_by, Some(owner.id));
    assert!(pause.paused_at.as_second() > 0);

    // Pausing twice keeps one row.
    app.post(format!("/repositories/{}/workflows/pause", repository.id))
        .acting_as(&owner)
        .form([("path", ".kiln/workflows/ci.toml")])
        .await
        .assert_redirect();

    let rows = app::models::WorkflowPause::query()
        .filter(app::models::WorkflowPause::repository_id.eq(repository.id))
        .count()
        .await?;

    assert_eq!(rows, 1, "one pause row per repository + path");

    Ok(())
}

/// T2 (build-step surface, repository-wide list): a firing masks a secret
/// held by an environment the job never names — the repository's secret
/// list covers every execution context, and the stored step output plus the
/// run page show the mask, never the raw value.
#[laravel::test]
async fn masking_covers_a_secret_held_by_another_environment_of_the_repository(
    app: Application,
) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    // The secret lives in an environment this job's steps never receive.
    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "other"),
            ("variables", "secret:DEPLOY_TOKEN=canary-token-9f8e7d6c"),
        ])
        .await
        .assert_redirect();

    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            ("canary.txt", "marker canary-token-9f8e7d6c\n"),
            (
                ".kiln/workflows/ci.toml",
                "name = \"CI\"\non = \"push\"\n\n[jobs.build]\nsteps = [{ run = \"cat canary.txt\" }]\n",
            ),
        ],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;
    assert_eq!(build.status, BuildStatus::Succeeded);

    let step = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .first_or_fail()
        .await?;
    let output = step.output.clone().unwrap_or_default();

    assert!(
        output.contains("marker"),
        "the non-secret text survives in the stored step output: {output}"
    );
    assert!(
        output.contains("[redacted]"),
        "the secret is masked in the stored step output: {output}"
    );
    assert!(
        !output.contains("canary-token-9f8e7d6c"),
        "the raw secret is absent from the stored step output: {output}"
    );

    app.get(format!("/builds/{}", build.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see("canary-token-9f8e7d6c");

    Ok(())
}

/// K4 (build-step surface, short value): a secret value shorter than four
/// bytes is never a mask needle in a build step either — the step output
/// keeps the echoed text instead of blanketing it.
#[laravel::test]
async fn masking_ignores_a_secret_shorter_than_four_bytes_in_a_build_step(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/environments", repository.id))
        .acting_as(&owner)
        .form([("name", "staging"), ("variables", "secret:TINY=abc")])
        .await
        .assert_redirect();

    common::seed_branch_with_files(
        &repository,
        "main",
        &[(
            ".kiln/workflows/ci.toml",
            "name = \"CI\"\non = \"push\"\n\n[jobs.build]\nenvironment_vars = \"staging\"\nsteps = [{ run = \"echo $ENV_TINY and ordinary words\" }]\n",
        )],
    )
    .await?;

    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    let build = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .first_or_fail()
        .await?;
    assert_eq!(build.status, BuildStatus::Succeeded);

    let step = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .first_or_fail()
        .await?;
    let output = step.output.clone().unwrap_or_default();

    assert!(
        output.contains("abc and ordinary words"),
        "a three-byte secret value is never a mask needle, so the text survives: {output}"
    );
    assert!(
        !output.contains("[redacted]"),
        "no blanket masking happened in the step output: {output}"
    );

    Ok(())
}
