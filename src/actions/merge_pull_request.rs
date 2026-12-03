use laravel::process::Process;
use laravel::time::ToSpan;

use crate::models::PullRequest;
use crate::support::{merge_dir, repository_dir};

/// Merges a pull request's head branch into its base branch and pushes the
/// merge commit back to kiln. Returns the merge commit's SHA.
///
/// For a real forge, the merge would run through a job queue with conflict
/// detection in the UI; this keep-it-simple version fails loudly on conflict.
pub async fn merge_pull_request(pr: &PullRequest) -> laravel::Result<String> {
    let dir = merge_dir(pr.id);

    tokio::fs::remove_dir_all(&dir).await.ok();

    Process::new([
        "git",
        "clone",
        "--branch",
        &pr.base_branch,
        &repository_dir(pr.repository_id),
        &dir,
    ])
    .timeout(2.minutes())
    .run()
    .await?
    .ensure_successful()?;

    let head = format!("origin/{}", pr.head_branch);

    match Process::new(["git", "-C", &dir, "merge", "--no-ff", &head])
        .timeout(2.minutes())
        .run()
        .await
    {
        Ok(result) if result.successful() => {}
        Ok(result) => {
            tokio::fs::remove_dir_all(&dir).await.ok();

            laravel::abort!(
                409,
                "merging {} into {} conflicts: {}",
                head,
                pr.base_branch,
                result.error_output().trim()
            );
        }
        Err(error) => {
            tokio::fs::remove_dir_all(&dir).await.ok();

            return Err(error.into());
        }
    }

    Process::new(["git", "-C", &dir, "push", "origin", &pr.base_branch])
        .timeout(2.minutes())
        .run()
        .await?
        .ensure_successful()?;

    let sha = Process::new(["git", "-C", &dir, "rev-parse", "HEAD"])
        .run()
        .await?
        .ensure_successful()?
        .output()
        .trim()
        .to_owned();

    tokio::fs::remove_dir_all(&dir).await.ok();

    Ok(sha)
}
