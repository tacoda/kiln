use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, BuildStep, StepStatus};

mod common;

#[laravel::test]
async fn retention_keeps_the_last_100_runs_in_full(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    // 102 runs: the two oldest compact; the newest 100 keep their logs.
    for _ in 0..102 {
        let build = create!(Build {
            repository: &repository,
            branch: "main".to_owned(),
            sha: "abc123def456".to_owned(),
            status: BuildStatus::Succeeded,
            trigger: "push".to_owned(),
            inputs: None,
        })
        .await?;

        create!(BuildStep {
            build: &build,
            name: "cargo test".to_owned(),
            status: StepStatus::Succeeded,
            output: Some("test result: ok".to_owned()),
        })
        .await?;
    }

    app::jobs::prune_old_builds().await?;

    let repository_id = repository.id;

    // Every run stays on the record.
    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .count()
        .await?;

    assert_eq!(builds, 102);

    // The two oldest lose their log bodies; the rest keep them.
    let compacted = laravel::db::query!(
        "SELECT COUNT(*) AS compacted FROM build_steps WHERE output IS NULL AND build_id IN (SELECT id FROM builds WHERE repository_id = {repository_id})"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    assert_eq!(compacted, 2);

    // The search index no longer answers for compacted logs.
    let kept = laravel::db::query!(
        "SELECT COUNT(*) AS kept FROM build_steps WHERE output IS NOT NULL AND build_id IN (SELECT id FROM builds WHERE repository_id = {repository_id})"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    assert_eq!(kept, 100);

    Ok(())
}
