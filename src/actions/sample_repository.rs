use std::collections::HashSet;

use laravel::db::Json;
use laravel::model::create;

use crate::models::{Build, Repository, User};
use crate::support;
use crate::workflows::definition;

/// The workflow file a sample repository is seeded with and fired by hand.
pub const SAMPLE_WORKFLOW: &str = ".kiln/workflows/hello.toml";

const SAMPLE_README: &str = r#"# Your sample repository

This repository was seeded for you by one click on "Try a sample repository".
Its workflow at `.kiln/workflows/hello.toml` already ran once and passed —
you are looking at a green run right now.

What to try next:

1. Open a change request from this repository's page.
2. Edit `notes/hello.txt` in the browser and commit — the workflow fires again.
3. Land the change request once the run passes.
"#;

const SAMPLE_NOTES: &str = "A small file to edit in the browser and fire the checks.\n";

/// The sample workflow: shell-only jobs — one parallel pair and one job that
/// needs both — that pass in seconds with no network, installs, or LLM.
const SAMPLE_HELLO_WORKFLOW: &str = r#"name = "Hello"
on = ["manual", "push"]

# Two jobs run in parallel; summarize runs once both of them pass.
[jobs.greet]
steps = [
    { run = "echo \"hello from your sample repository\"" },
]

[jobs.check-readme]
steps = [
    { run = "test -f README.md && echo \"the README is right here\"" },
]

[jobs.summarize]
needs = ["greet", "check-readme"]
steps = [
    { run = "echo \"both checks passed — open a change request to try the loop\"" },
]
"#;

/// The exact files seeded into a sample repository's default branch.
pub const SAMPLE_FILES: &[(&str, &str)] = &[
    ("README.md", SAMPLE_README),
    ("notes/hello.txt", SAMPLE_NOTES),
    (SAMPLE_WORKFLOW, SAMPLE_HELLO_WORKFLOW),
];

/// The first free sample name given the taken ones: `sample`, `sample-2`,
/// `sample-3`, ... Names are globally unique, so every taken name counts.
pub fn sample_name(taken: &HashSet<String>) -> String {
    if !taken.contains("sample") {
        return "sample".to_owned();
    }

    let mut next = 2;

    loop {
        let candidate = format!("sample-{next}");

        if !taken.contains(&candidate) {
            return candidate;
        }

        next += 1;
    }
}

/// One click on "Try a sample repository". The user's existing sample
/// repository is reused — its latest run is returned, and a manual run starts
/// only when none exists — otherwise a uniquely named repository is created,
/// seeded with [`SAMPLE_FILES`], and a manual run of the sample workflow is
/// fired on its default branch through the existing run pipeline. A seeding
/// failure removes the half-made repository and refuses inline; an archived
/// sample refuses a new run. Returns the repository and the run to land on.
pub async fn create_sample(user: &User) -> laravel::Result<(Repository, Option<Build>)> {
    support::with_repository_creation(|| async {
        // Reuse the user's existing sample repository when one exists.
        let existing = Repository::query()
            .filter(Repository::user_id.eq(user.id))
            .order_by(Repository::id.asc())
            .get()
            .await?
            .into_iter()
            .find(|repository| Repository::is_sample(&repository.name));

        if let Some(repository) = existing {
            repository.ensure_writable()?;

            let latest = Build::query()
                .filter(Build::repository_id.eq(repository.id))
                .order_by(Build::id.desc())
                .first()
                .await?;

            let build = match latest {
                Some(build) => build,
                None => start_sample_run(&repository).await?,
            };

            return Ok((repository, Some(build)));
        }

        // Parse the constant at seed time, so a format drift fails this
        // action instead of the user's run.
        definition::parse(SAMPLE_WORKFLOW, SAMPLE_HELLO_WORKFLOW)?;

        let taken: HashSet<String> = Repository::query().pluck(Repository::name).await?.into_iter().collect();

        let name = sample_name(&taken);

        let repository = create!(Repository {
            archived: false,
            user,
            name: &name,
            description: None,
            commands: (Json(Vec::new())),
        })
        .await?;

        // Same order as the web create: bare repository, seed commit, then the
        // default-branch hook last, because the hook refuses direct pushes to
        // the default branch.
        let result = async {
            support::create_repository_locked(repository.id).await?;
            support::seed_sample_repository(repository.id, SAMPLE_FILES).await?;
            support::install_default_branch_hook(repository.id).await?;

            start_sample_run(&repository).await
        }
        .await;

        match result {
            Ok(build) => {
                crate::actions::record_journey(
                    &repository,
                    "sample.created",
                    &format!("{} created the sample repository '{name}'", user.name),
                    None,
                    Some(&build),
                    None,
                    Some(user),
                )
                .await?;

                Ok((repository, Some(build)))
            }
            Err(error) => {
                tokio::fs::remove_dir_all(support::repository_dir(repository.id))
                    .await
                    .ok();

                repository.delete().await?;

                Err(support::refused(format!(
                    "the sample repository was created but its setup failed: {error}"
                ))
                .into())
            }
        }
    })
    .await
}

/// Fires the sample workflow by hand on the repository's default branch,
/// through the existing manual-run path — exactly like a person's manual run.
async fn start_sample_run(repository: &Repository) -> laravel::Result<Build> {
    let branch = support::default_branch(repository.id).await?;

    let Some(sha) = support::head_sha(repository.id, &branch).await? else {
        return Err(support::refused(format!("the default branch '{branch}' has no commits to run")).into());
    };

    let runs = crate::jobs::start_runs(
        repository.id,
        &branch,
        &sha,
        "manual",
        None,
        Some(SAMPLE_WORKFLOW),
        true,
    )
    .await?;

    let build_id = runs
        .first()
        .copied()
        .ok_or_else(|| support::refused("the sample workflow did not start a run"))?;

    let build = Build::find_or_fail(build_id).await?;

    crate::actions::record_journey(
        repository,
        "sample.run_started",
        &format!("the sample run #{} started on {branch}", build.id),
        None,
        Some(&build),
        None,
        None,
    )
    .await?;

    Ok(build)
}
