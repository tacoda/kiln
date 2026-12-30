use laravel::process;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, BuildStep, Repository, StepStatus};
use app::support;
use app::workflows::definition::{self, StepKind};

mod common;

/// The workflow file the sample repository is seeded with.
const SAMPLE_WORKFLOW: &str = ".kiln/workflows/hello.toml";

/// The exact file set the sample repository is seeded with, sorted.
const SAMPLE_TREE: [&str; 3] = [".kiln/workflows/hello.toml", "README.md", "notes/hello.txt"];

/// The sample workflow's job names: one parallel pair, plus one job that
/// needs both of them.
const SAMPLE_ROOT_JOBS: [&str; 2] = ["check-readme", "greet"];
const SAMPLE_DEPENDENT_JOB: &str = "summarize";

#[laravel::test]
async fn guests_cannot_start_a_sample_repository_and_are_sent_to_login(app: Application) -> laravel::Result<()> {
    app.post("/sample-repository").await.assert_redirect_to("/login");

    let repositories = Repository::query().count().await?;
    assert_eq!(repositories, 0, "a guest's refused click creates no repository row");

    Ok(())
}

#[laravel::test]
async fn one_click_seeds_a_sample_repository_and_lands_on_its_passing_run(app: Application) -> laravel::Result<()> {
    let user = common::fresh_user("Taylor").await?;

    // One click on "Try a sample repository".
    let response = common::try_sample_repository(&app, &user).await;

    // Exactly one repository owned by the user, under the first free sample
    // name.
    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(
        repositories.len(),
        1,
        "one click creates exactly one repository owned by the user: {:?}",
        repositories
            .iter()
            .map(|repository| &repository.name)
            .collect::<Vec<_>>()
    );
    let repository = repositories[0].clone();
    assert_eq!(
        repository.name, "sample",
        "a fresh user's sample takes the first candidate name"
    );

    let branch = support::default_branch(repository.id).await?;

    // Exactly one run, fired by hand on the sample workflow.
    let builds = common::builds_of(repository.id).await?;
    assert_eq!(builds.len(), 1, "one click starts exactly one run");
    let build = builds[0].clone();
    assert_eq!(build.trigger, "manual", "the sample run is a manual run");
    assert_eq!(
        build.workflow_path.as_deref(),
        Some(SAMPLE_WORKFLOW),
        "the sample run belongs to the seeded hello workflow"
    );
    assert_eq!(build.branch, branch, "the sample run fires on the default branch");

    // The click redirects to the run page.
    response
        .assert_status(303)
        .assert_redirect_to(format!("/builds/{}", build.id));

    // The seeded default-branch tree is exactly the sample files.
    let tree = common::head_tree_paths(repository.id).await?;
    assert_eq!(
        tree, SAMPLE_TREE,
        "the seeded default-branch tree holds exactly the sample files"
    );

    let readme = common::file_on_branch(repository.id, &branch, "README.md")
        .await?
        .expect("the seeded tree holds a README");
    assert!(!readme.is_empty(), "the seeded README is not empty");

    let notes = common::file_on_branch(repository.id, &branch, "notes/hello.txt")
        .await?
        .expect("the seeded tree holds the small text file");
    assert!(!notes.is_empty(), "the seeded text file is not empty");

    // The seeded workflow parses, runs by hand, and is shell-only: one
    // parallel pair of root jobs and one job needing both.
    let text = common::file_on_branch(repository.id, &branch, SAMPLE_WORKFLOW)
        .await?
        .expect("the seeded tree holds the sample workflow");
    let workflow = definition::parse(SAMPLE_WORKFLOW, &text)?;

    assert!(workflow.manual(), "the sample workflow declares the manual trigger");

    let triggers: Vec<String> = workflow.trigger.named().into_iter().map(|(name, _)| name).collect();
    assert!(
        triggers.iter().any(|trigger| trigger == "manual") && triggers.iter().any(|trigger| trigger == "push"),
        "the sample workflow fires on manual and push: {triggers:?}"
    );

    let plans = workflow.into_job_plans(true)?;

    let mut job_names: Vec<&str> = plans.iter().map(|plan| plan.name.as_str()).collect();
    job_names.sort_unstable();
    assert_eq!(
        job_names,
        ["check-readme", "greet", "summarize"],
        "the sample workflow declares the parallel pair and the dependent job"
    );

    let mut root_names: Vec<&str> = plans
        .iter()
        .filter(|plan| plan.needs.is_empty())
        .map(|plan| plan.name.as_str())
        .collect();
    root_names.sort_unstable();
    assert_eq!(root_names, SAMPLE_ROOT_JOBS, "two root jobs form the parallel wave");

    let dependent = plans
        .iter()
        .find(|plan| !plan.needs.is_empty())
        .expect("one job depends on the roots");
    assert_eq!(dependent.name, SAMPLE_DEPENDENT_JOB);

    let mut needs = dependent.needs.clone();
    needs.sort();
    assert_eq!(needs, SAMPLE_ROOT_JOBS, "the dependent job needs both roots");

    for plan in &plans {
        for step in &plan.steps {
            assert!(
                matches!(&step.kind, StepKind::Run(_)),
                "job {} step {} is a shell run, not an agent or person gate: {:?}",
                plan.name,
                step.name,
                step.kind
            );
        }
    }

    // The real pipeline consumed the seeded file: the run and every step
    // passed with real shell commands — no network, installs, or LLM.
    let build = Build::find_or_fail(build.id).await?;
    assert_eq!(build.status, BuildStatus::Succeeded, "the sample run passed: {build:?}");

    let steps = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id))
        .order_by(BuildStep::id.asc())
        .get()
        .await?;

    let step_names: Vec<&str> = steps.iter().map(|step| step.name.as_str()).collect();
    assert_eq!(steps.len(), 3, "one step per sample job ran: {step_names:?}");

    for job in [SAMPLE_ROOT_JOBS[0], SAMPLE_ROOT_JOBS[1], SAMPLE_DEPENDENT_JOB] {
        let prefix = format!("{job} /");
        let step = steps
            .iter()
            .find(|step| step.name.starts_with(&prefix))
            .unwrap_or_else(|| panic!("the run has a {prefix}* step: {step_names:?}"));
        assert_eq!(
            step.status,
            StepStatus::Succeeded,
            "step {} passed: {:?}",
            step.name,
            step.output
        );
        assert!(
            step.output.as_deref().is_some_and(|output| !output.is_empty()),
            "step {} ran a real shell command and produced output",
            step.name
        );
    }

    // The user lands on the live run page.
    app.get(format!("/builds/{}", build.id))
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_second_click_reuses_the_sample_repository_and_its_latest_run(app: Application) -> laravel::Result<()> {
    let user = common::fresh_user("Taylor").await?;

    let first = common::try_sample_repository(&app, &user).await;

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(repositories.len(), 1);
    let repository = repositories[0].clone();

    let builds = common::builds_of(repository.id).await?;
    assert_eq!(builds.len(), 1);
    let latest_build = builds[0].clone();

    first.assert_redirect_to(format!("/builds/{}", latest_build.id));

    // The second click redirects to the existing latest run and adds nothing.
    let second = common::try_sample_repository(&app, &user).await;
    second.assert_redirect_to(format!("/builds/{}", latest_build.id));

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(
        repositories.len(),
        1,
        "the second click adds no repository row: {:?}",
        repositories
            .iter()
            .map(|repository| &repository.name)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        repositories[0].id, repository.id,
        "both clicks resolve to the same repository"
    );

    let builds = common::builds_of(repository.id).await?;
    assert_eq!(
        builds.len(),
        1,
        "the second click starts no new run while one exists at the head: {builds:?}"
    );

    Ok(())
}

#[laravel::test]
async fn two_concurrent_clicks_leave_a_single_sample_repository(app: Application) -> laravel::Result<()> {
    let user = common::fresh_user("Taylor").await?;

    let (first, second) = tokio::join!(
        common::try_sample_repository(&app, &user),
        common::try_sample_repository(&app, &user),
    );

    first.assert_redirect();
    second.assert_redirect();

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(
        repositories.len(),
        1,
        "two concurrent clicks serialize into one sample repository: {:?}",
        repositories
            .iter()
            .map(|repository| &repository.name)
            .collect::<Vec<_>>()
    );
    assert_eq!(repositories[0].name, "sample");

    Ok(())
}

#[laravel::test]
async fn a_failed_sample_repository_seed_is_refused_and_leaves_nothing_behind(app: Application) -> laravel::Result<()> {
    let user = common::fresh_user("Taylor").await?;

    let dirs_before = common::repository_dirs().await?;

    // The seeded commit's push fails.
    let _processes = process::fake().with("git push origin *", |_invocation: &process::Invocation| {
        process::result().exit_code(1)
    });

    common::try_sample_repository(&app, &user).await.assert_status(409);

    assert!(
        common::repositories_of(user.id).await?.is_empty(),
        "a failed seed leaves no repository row behind"
    );

    let new_dirs: Vec<_> = common::repository_dirs()
        .await?
        .into_iter()
        .filter(|dir| !dirs_before.contains(dir))
        .collect();
    assert!(
        new_dirs.is_empty(),
        "a failed seed leaves no repository directory behind: {new_dirs:?}"
    );

    Ok(())
}

#[laravel::test]
async fn a_taken_name_moves_the_sample_repository_to_the_next_candidate(app: Application) -> laravel::Result<()> {
    let _taken = common::seed_repository("Ada", "sample").await?;

    let user = common::fresh_user("Taylor").await?;

    common::try_sample_repository(&app, &user).await.assert_redirect();

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(repositories.len(), 1);
    assert_eq!(
        repositories[0].name, "sample-2",
        "with sample taken, the next free candidate is sample-2"
    );

    Ok(())
}

#[laravel::test]
async fn two_taken_names_move_the_sample_repository_two_candidates_forward(app: Application) -> laravel::Result<()> {
    let _first = common::seed_repository("Ada", "sample").await?;
    let _second = common::seed_repository("Ben", "sample-2").await?;

    let user = common::fresh_user("Taylor").await?;

    common::try_sample_repository(&app, &user).await.assert_redirect();

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(repositories.len(), 1);
    assert_eq!(
        repositories[0].name, "sample-3",
        "with sample and sample-2 taken, the next free candidate is sample-3"
    );

    Ok(())
}

#[laravel::test]
async fn a_gap_in_taken_names_leaves_the_sample_repository_first_candidate_free(
    app: Application,
) -> laravel::Result<()> {
    let _taken = common::seed_repository("Ada", "sample-2").await?;

    let user = common::fresh_user("Taylor").await?;

    common::try_sample_repository(&app, &user).await.assert_redirect();

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(repositories.len(), 1);
    assert_eq!(
        repositories[0].name, "sample",
        "a gap at sample-2 does not move the candidate: sample is still free"
    );

    Ok(())
}

#[laravel::test]
async fn an_unrelated_name_does_not_move_the_sample_repository_candidate(app: Application) -> laravel::Result<()> {
    let _taken = common::seed_repository("Ada", "other").await?;

    let user = common::fresh_user("Taylor").await?;

    common::try_sample_repository(&app, &user).await.assert_redirect();

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(repositories.len(), 1);
    assert_eq!(
        repositories[0].name, "sample",
        "an unrelated name does not consume a sample candidate"
    );

    Ok(())
}

#[laravel::test]
async fn an_archived_sample_repository_refuses_a_new_run_and_stays(app: Application) -> laravel::Result<()> {
    let user = common::fresh_user("Taylor").await?;

    common::try_sample_repository(&app, &user).await.assert_redirect();

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(repositories.len(), 1);
    let repository = repositories[0].clone();

    let builds = common::builds_of(repository.id).await?;
    assert_eq!(builds.len(), 1);

    // The sample is archived between clicks.
    app.post(format!("/repositories/{}/archive", repository.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    common::try_sample_repository(&app, &user).await.assert_status(409);

    let repositories = common::repositories_of(user.id).await?;
    assert_eq!(
        repositories.len(),
        1,
        "an archived sample is reused, not deleted: {:?}",
        repositories
            .iter()
            .map(|repository| &repository.name)
            .collect::<Vec<_>>()
    );
    assert!(repositories[0].archived);

    let builds = common::builds_of(repository.id).await?;
    assert_eq!(builds.len(), 1, "no new run starts on an archived sample");

    Ok(())
}
