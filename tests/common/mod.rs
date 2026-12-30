use laravel::model::create;
use laravel::process::Process;
use laravel::testing::prelude::*;

use app::models::Repository;
use app::support;

/// Creates a repository row plus its bare git directory with a `main` branch
/// holding one commit. Returns the repository and the commit's SHA.
pub async fn seed_repository(user_name: &str, name: &str) -> laravel::Result<(Repository, String)> {
    let user = create!(app::models::User {
        name: user_name.to_owned(),
        email: format!("{user_name}@example.com"),
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name,
        commands: (laravel::db::Json(vec!["echo building".to_owned(), "echo testing".to_owned()])),
    })
    .await?;

    support::create_repository(repository.id).await?;

    let work = work_dir(repository.id);

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["init", "--initial-branch=main"]).await?;
    tokio::fs::write(format!("{work}/README.md"), "# kiln\n").await?;
    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", "first"]).await?;

    let sha = git_output(&work, ["rev-parse", "HEAD"]).await?;

    git(&work, ["push", &support::repository_dir(repository.id), "--all"]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok((repository, sha))
}

/// Seeds a change request whose branch declares an agent review, with the
/// branch fired and no agent reported yet.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_reviewed_change_request(
    app: &laravel::Application,
) -> laravel::Result<(Repository, app::models::User, app::models::ChangeRequest)> {
    use laravel::model::create;

    let (repository, _sha) = seed_repository("Taylor", "kiln-demo").await?;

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
        .form([("title", "Reviewed by the kiln")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    seed_branch_with_files(
        &repository,
        &change_request.head_branch,
        &[(
            ".kiln/workflows/ci.toml",
            "name = \"CI\"\non = [\"push\", \"change_request\"]\n\n[jobs.test]\nsteps = [\n    { run = \"echo testing\" },\n]\n\n[jobs.review]\nneeds = [\"test\"]\nsteps = [\n    { uses = \"kiln/agent\", with = { prompt = \"review the diff\" } },\n]\n",
        )],
    )
    .await?;

    // The change branch fires; no provider is connected, so the declared
    // review skips with a recorded notice.
    app.job(app::jobs::AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await;

    Ok((repository, author, change_request))
}

/// Adds a branch with one new commit, and pushes it to the bare repository.
/// The commit rewrites `README.md`, so two seeded branches conflict.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_branch(repository: &Repository, name: &str) -> laravel::Result<()> {
    let work = format!("{}-{}", work_dir(repository.id), name);

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["clone", &support::repository_dir(repository.id), "."]).await?;
    git(&work, ["switch", "-c", name]).await?;
    tokio::fs::write(format!("{work}/README.md"), format!("# {name}\n")).await?;
    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", name]).await?;
    git(&work, ["push", "origin", name]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(())
}

pub fn work_dir(repository_id: u64) -> String {
    laravel::config()
        .app
        .storage_path(format!("app/test-work/{repository_id}"))
        .to_string_lossy()
        .into_owned()
}

async fn git<'a>(work: &'a str, args: impl IntoIterator<Item = &'a str>) -> laravel::Result<()> {
    let full = ["git", "-C", work].into_iter().chain(args);

    Process::new(full).run().await?.ensure_successful()?;

    Ok(())
}

async fn git_configured<'a>(work: &'a str, args: impl IntoIterator<Item = &'a str>) -> laravel::Result<()> {
    let identity = ["user.email=taylor@example.com", "user.name=Taylor"];

    let full = ["git", "-C", work, "-c", identity[0], "-c", identity[1]]
        .into_iter()
        .chain(args);

    Process::new(full).run().await?.ensure_successful()?;

    Ok(())
}

async fn git_output<'a>(work: &'a str, args: impl IntoIterator<Item = &'a str>) -> laravel::Result<String> {
    let full = ["git", "-C", work].into_iter().chain(args);

    let result = Process::new(full).run().await?.ensure_successful()?;

    Ok(result.output().trim().to_owned())
}

/// Adds a branch with the given files committed on top of the default branch, and
/// pushes it to the bare repository.
#[allow(dead_code, reason = "each test crate compiles this file; not all need every helper")]
pub async fn seed_branch_with_files(
    repository: &Repository,
    name: &str,
    files: &[(&str, &str)],
) -> laravel::Result<()> {
    let work = format!("{}-{}", work_dir(repository.id), name);

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    git(&work, ["clone", &support::repository_dir(repository.id), "."]).await?;

    if git(&work, ["checkout", name]).await.is_err() {
        git(&work, ["checkout", "-b", name]).await?;
    }

    for (path, contents) in files {
        let full = format!("{work}/{path}");
        tokio::fs::create_dir_all(std::path::Path::new(&full).parent().unwrap()).await?;
        tokio::fs::write(full, contents).await?;
    }

    git(&work, ["add", "-A"]).await?;
    git_configured(&work, ["commit", "-m", name]).await?;
    git(&work, ["push", "origin", name]).await?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(())
}
