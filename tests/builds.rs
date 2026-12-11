use laravel::mail;
use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, BuildStep, StepStatus};
use app::workflows::BuildPipeline;

mod common;

#[laravel::test]
async fn a_pipeline_runs_every_command(app: Application) -> laravel::Result<()> {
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

    // The commands would clone kiln's own repo and run shell scripts; fake
    // both so the test stays hermetic.
    let processes = process::fake()
        .with("git clone *", "")
        .with("sh -c *", |command: &process::Invocation| {
            let args: Vec<String> = command
                .arguments()
                .iter()
                .map(|argument| argument.to_string_lossy().to_string())
                .collect();

            match args.as_slice() {
                [_, argument] if argument.ends_with("building") => process::result().output("building\n"),
                [_, argument] if argument.ends_with("testing") => process::result().output("testing\n"),
                _ => process::result().exit_code(127),
            }
        })
        .prevent_stray_processes();

    let run = app
        .workflow(BuildPipeline {
            build_id: build.id,
            commands: repository.commands.0.clone(),
            jobs: Vec::new(),
            runner_limit: 4,
            verbose_logs: true,
            inputs: None,
        })
        .await;

    run.assert_completed();

    processes.assert_ran_times("sh -c 'echo building'", 1);
    processes.assert_ran_times("sh -c 'echo testing'", 1);

    let build = Build::find_or_fail(build.id).await?;

    assert_eq!(build.status, BuildStatus::Succeeded);
    assert!(build.finished_at.is_some());
    assert!(build.run_id.is_some());

    let step = BuildStep::first_where(BuildStep::name.eq("command 0")).await?.unwrap();

    assert_eq!(step.status, StepStatus::Succeeded);
    assert_eq!(step.output.as_deref(), Some("building\n"));

    Ok(())
}

#[laravel::test]
async fn a_failed_pipeline_mails_the_owner(app: Application) -> laravel::Result<()> {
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

    let _processes = process::fake()
        .with("git clone *", "")
        .with("sh -c *", |command: &process::Invocation| {
            let args: Vec<String> = command
                .arguments()
                .iter()
                .map(|argument| argument.to_string_lossy().to_string())
                .collect();

            match args.as_slice() {
                [_, argument] if argument.ends_with("building") => process::result().output("building\n"),
                [_, argument] if argument.ends_with("testing") => process::result().output("failing\n").exit_code(1),
                _ => process::result().exit_code(127),
            }
        })
        .prevent_stray_processes();

    let mails = mail::fake();
    let _http = laravel::http::client::fake();

    let run = app
        .workflow(BuildPipeline {
            build_id: build.id,
            commands: repository.commands.0.clone(),
            jobs: Vec::new(),
            runner_limit: 4,
            verbose_logs: true,
            inputs: None,
        })
        .await;

    run.assert_retrying("command 1");

    // Exhaust the step's three attempts, travelling past each backoff.
    app.travel(2.minutes());
    run.advance().await;
    app.travel(2.minutes());
    run.advance().await;

    run.assert_failed();

    let build = Build::find_or_fail(build.id).await?;

    assert_eq!(build.status, BuildStatus::Failed);

    mails.assert_sent_where::<app::mail::BuildFailed>(|message| message.has_to("taylor@example.com"));

    Ok(())
}

#[laravel::test]
async fn a_run_reruns_itself_as_a_new_firing(app: Application) -> laravel::Result<()> {
    use laravel::db::Json;
    use serde_json::json;

    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: sha.clone(),
        status: BuildStatus::Failed,
        trigger: "manual".to_owned(),
        inputs: Some(Json(json!({ "environment": "staging" }))),
    })
    .await?;

    app.post(format!("/builds/{}/re-runs", build.id))
        .acting_as(&repository.user().first_or_fail().await?)
        .await
        .assert_redirect();

    let rerun = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::id.ne(build.id))
        .first_or_fail()
        .await?;

    assert_eq!(rerun.branch, "main");
    assert_eq!(rerun.sha, sha);
    assert_eq!(rerun.trigger, "manual");
    assert_eq!(rerun.inputs, Some(Json(json!({ "environment": "staging" }))));
    assert_ne!(rerun.status, BuildStatus::Queued, "the re-run fires again");

    // A member without write access can't re-run someone's firing.
    let stranger = create!(app::models::User {
        name: "Mallory".to_owned(),
        email: "mallory@example.com".to_owned(),
        password: "password",
    })
    .await?;

    app.post(format!("/builds/{}/re-runs", build.id))
        .acting_as(&stranger)
        .await
        .assert_client_error();

    Ok(())
}

#[laravel::test]
async fn a_queued_firing_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: BuildStatus::Queued,
        trigger: "manual".to_owned(),
        inputs: None,
    })
    .await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/builds/{}/cancels", build.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Cancelled);

    Ok(())
}
