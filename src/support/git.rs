use laravel::config;
use laravel::process::Process;
use tokio::sync::Mutex;

/// Filesystem paths for the git data kiln manages on disk. These are absolute
/// paths (anchored at the application's base path) so git commands launched
/// from other working directories can always resolve them.
pub fn repository_dir(repository_id: u64) -> String {
    config()
        .app
        .storage_path(format!("repos/{repository_id}.git"))
        .display()
        .to_string()
}

pub fn build_dir(build_id: u64) -> String {
    config()
        .app
        .storage_path(format!("builds/{build_id}"))
        .display()
        .to_string()
}

pub fn merge_dir(pull_request_id: u64) -> String {
    config()
        .app
        .storage_path(format!("merges/{pull_request_id}"))
        .display()
        .to_string()
}

/// Serializes bare-repository creation, so concurrent tests (which share this
/// filesystem but not their databases) can't interleave `git init` on the
/// same directory.
static REPOSITORY_CREATION: Mutex<()> = Mutex::const_new(());

pub async fn create_repository(repository_id: u64) -> laravel::Result<()> {
    let _guard = REPOSITORY_CREATION.lock().await;

    let dir = repository_dir(repository_id);

    tokio::fs::remove_dir_all(&dir).await.ok();

    Process::new(["git", "init", "--bare", "--initial-branch=main", &dir])
        .run()
        .await?
        .ensure_successful()?;

    // http-backend refuses anonymous pushes unless `http.receivepack` allows it.
    Process::new(["git", "--git-dir", &dir, "config", "http.receivepack", "true"])
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

pub async fn default_branch(repository_id: u64) -> laravel::Result<String> {
    let result = Process::new(["git", "symbolic-ref", "--short", "HEAD"])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(result.output().trim().to_owned())
}

pub async fn head_sha(repository_id: u64, branch: &str) -> laravel::Result<Option<String>> {
    match Process::new(["git", "rev-parse", branch])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) if result.successful() => Ok(Some(result.output().trim().to_owned())),
        _ => Ok(None),
    }
}

/// Creates a bare repository when it doesn't exist yet.
pub async fn ensure_repository_dir(repository_id: u64) -> laravel::Result<()> {
    if tokio::fs::metadata(repository_dir(repository_id)).await.is_ok() {
        return Ok(());
    }

    create_repository(repository_id).await
}
