use crate::models::{Build, BuildStatus, Repository, WorkflowSchedule};
use crate::support;
use crate::workflows::definition;
use laravel::model::create;

/// The scheduler's minute tick: walk the repositories, read each trunk's
/// workflow files, and fire the schedules whose next occurrence after
/// their last firing has already passed.
pub async fn fire_due_workflows() -> laravel::Result<()> {
    let now = laravel::now();

    let repositories = Repository::query().get().await?;

    for repository in repositories {
        let branch = support::default_branch(repository.id).await?;

        let Some(sha) = support::head_sha(repository.id, &branch).await? else {
            continue;
        };

        for (path, text) in support::workflow_files(repository.id, &branch).await? {
            // A file that doesn't parse can't name its triggers; the loud
            // failure belongs to the firing it would break, not the tick.
            let Ok(workflow) = definition::parse(&path, &text) else {
                continue;
            };

            let crons = workflow.schedules();

            if crons.is_empty() {
                continue;
            }

            let Some(mut schedule) = WorkflowSchedule::query()
                .filter(WorkflowSchedule::repository_id.eq(repository.id) & WorkflowSchedule::path.eq(&path))
                .first()
                .await?
            else {
                // First sighting: the counting starts now, so a workflow
                // that lands at 3:01 doesn't fire for the 3:00 tick.
                create!(WorkflowSchedule {
                    repository: &repository,
                    path: path.clone(),
                    last_fired_at: now.timestamp(),
                })
                .await?;

                continue;
            };

            let last_fired_at = schedule.last_fired_at.unwrap_or(now.timestamp());

            if !crons
                .iter()
                .any(|cron| due(cron, last_fired_at.as_second(), now.timestamp().as_second()))
            {
                continue;
            }

            let build = create!(Build {
                repository: &repository,
                branch: branch.clone(),
                sha: sha.clone(),
                status: BuildStatus::Queued,
                trigger: "schedule".to_owned(),
                inputs: None,
            })
            .await?;

            crate::jobs::start_pipeline(&build, "schedule", None).await?;

            laravel::model::update!(schedule {
                last_fired_at: now.timestamp(),
            })
            .await?;
        }
    }

    Ok(())
}

/// Whether the cron's first occurrence after `last` has already passed.
fn due(cron: &str, last_fired: i64, now: i64) -> bool {
    let mut options = cronexpr::ParseOptions::default();

    options.fallback_timezone_option = cronexpr::FallbackTimezoneOption::UTC;

    let Ok(crontab) = cronexpr::parse_crontab_with(cron, options) else {
        return false;
    };

    let Ok(last) = cronexpr::MakeTimestamp::from_second(last_fired) else {
        return false;
    };

    let Ok(mut times) = crontab.iter_after(last) else {
        return false;
    };

    times
        .next()
        .and_then(|next| next.ok())
        .is_some_and(|next| next.timestamp().as_second() <= now)
}
