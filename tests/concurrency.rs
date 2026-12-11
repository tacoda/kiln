use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::concurrency;
use app::models::{Build, BuildStatus};

mod common;

#[laravel::test]
async fn a_group_lets_one_run_hold_the_lock_at_a_time(_app: Application) -> laravel::Result<()> {
    let (repository, sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let first = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: sha.clone(),
        status: BuildStatus::Queued,
        trigger: "manual".to_owned(),
        concurrency_group: Some("deploy".to_owned()),
        inputs: None,
    })
    .await?;

    let second = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha,
        status: BuildStatus::Queued,
        trigger: "manual".to_owned(),
        concurrency_group: Some("deploy".to_owned()),
        inputs: None,
    })
    .await?;

    assert!(concurrency::try_acquire(&first).await?);
    assert!(!concurrency::try_acquire(&second).await?);

    concurrency::release(&first).await;

    assert!(concurrency::try_acquire(&second).await?);

    Ok(())
}
