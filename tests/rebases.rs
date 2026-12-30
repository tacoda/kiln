use laravel::model::create;
use laravel::process::Process;
use laravel::testing::prelude::*;

use app::models::{Build, ChangeRequest};
use app::support;

mod common;

/// Moves the base branch by one commit, so a change request cut before it is no
/// longer fast-forwardable.
async fn push_commit_onto_base(repository: &app::models::Repository) -> laravel::Result<()> {
    let work = format!("{}-base", common::work_dir(repository.id));

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    Process::new(["git", "clone", &support::repository_dir(repository.id), "."])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    // The base commit rewrites README.md, so a change that also rewrites
    // it conflicts.
    tokio::fs::write(format!("{work}/README.md"), "moved\n").await?;

    Process::new(["git", "add", "-A"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-c",
        "user.email=taylor@kiln.test",
        "-c",
        "user.name=Taylor",
        "commit",
        "-m",
        "base moves",
    ])
    .path(&work)
    .run()
    .await?
    .ensure_successful()?;

    Process::new(["git", "push", "origin", "main"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(())
}

#[laravel::test]
async fn a_moved_base_rebases_in_the_worktree(app: Application) -> laravel::Result<()> {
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
        .form([("title", "Rebased onto the moved base branch")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // The author commits a non-conflicting change in the worktree.
    support::write_worktree_file(&change_request, "docs/notes.md", "fresh\n").await?;
    support::commit_worktree_as(&change_request, "the change", "Taylor", "taylor@kiln.test").await?;

    push_commit_onto_base(&repository).await?;

    // Landing refuses while the base branch has moved.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    // The rebase puts the branch back on the base branch, and checks fire on the
    // rewritten tip.
    app.post(format!("/change-requests/{}/rebases", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let fast_forwardable = support::is_ancestor(repository.id, "main", &change_request.head_branch).await?;
    assert!(fast_forwardable, "the branch should sit on the moved base branch");

    let firings = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .count()
        .await?;
    assert!(firings >= 1, "the rebase fires checks");

    Ok(())
}

#[laravel::test]
async fn a_conflicting_rebase_waits_in_the_files_tab(app: Application) -> laravel::Result<()> {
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
        .form([("title", "Conflicts with the base branch")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // Both sides rewrite the same file: the rebase cannot apply cleanly.
    support::write_worktree_file(&change_request, "README.md", "changed by the change\n").await?;
    let before =
        support::commit_worktree_as(&change_request, "rewrites the readme", "Taylor", "taylor@kiln.test").await?;

    push_commit_onto_base(&repository).await?;

    // The rebase keeps its state and routes to the files tab to settle it.
    app.post(format!("/change-requests/{}/rebases", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert!(support::rebase_in_progress(&change_request).await?);

    let conflicted = support::worktree_conflicts(&change_request).await?;
    assert_eq!(conflicted, vec!["README.md".to_owned()]);

    // The conflicted file sits in the worktree with its markers.
    let content = support::read_worktree_file(&change_request, "README.md").await?;
    assert!(content.contains("<<<<<<<"), "the editor shows the conflict");

    // Committing while the rebase runs is refused.
    app.post(format!("/change-requests/{}/files/commit", change_request.id))
        .acting_as(&author)
        .form([("message", "jumps the rebase")])
        .await
        .assert_status(409);

    // Continuing before the conflict is settled names the file.
    app.post(format!("/change-requests/{}/rebases/continue", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    // Settling the conflict the way the editor would, then continuing,
    // finishes the rebase and fires checks on the rewritten tip.
    support::write_worktree_file(&change_request, "README.md", "settled\n").await?;

    app.post(format!("/change-requests/{}/rebases/continue", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert!(!support::rebase_in_progress(&change_request).await?);

    let fast_forwardable = support::is_ancestor(repository.id, "main", &change_request.head_branch).await?;
    assert!(fast_forwardable, "the branch sits on the moved base branch");

    let firings = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .count()
        .await?;
    assert!(firings >= 1, "the continued rebase fires checks");

    // The settled resolution is what the branch carries now.
    let after = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();
    assert_ne!(before, after);

    Ok(())
}

#[laravel::test]
async fn an_aborted_rebase_returns_the_branch(app: Application) -> laravel::Result<()> {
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
        .form([("title", "Conflicts, then aborts")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    support::write_worktree_file(&change_request, "README.md", "changed by the change\n").await?;
    support::commit_worktree_as(&change_request, "rewrites the readme", "Taylor", "taylor@kiln.test").await?;

    push_commit_onto_base(&repository).await?;

    let before = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/rebases", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert!(support::rebase_in_progress(&change_request).await?);

    app.post(format!("/change-requests/{}/rebases/abort", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert!(!support::rebase_in_progress(&change_request).await?);

    // The branch keeps the tip it came in with: nothing was lost.
    let after = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();
    assert_eq!(before, after);

    Ok(())
}

/// Moves an arbitrary branch by one commit (a non-conflicting file), so a
/// change request based on it is no longer fast-forwardable.
async fn push_commit_onto_branch(repository: &app::models::Repository, branch: &str) -> laravel::Result<()> {
    let work = format!("{}-{}", common::work_dir(repository.id), branch.replace('/', "_"));

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    Process::new(["git", "clone", &support::repository_dir(repository.id), "."])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    Process::new(["git", "checkout", branch])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    tokio::fs::write(format!("{work}/NOTES.md"), format!("{branch} moved\n")).await?;

    Process::new(["git", "add", "-A"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-c",
        "user.email=taylor@kiln.test",
        "-c",
        "user.name=Taylor",
        "commit",
        "-m",
        "base moves",
    ])
    .path(&work)
    .run()
    .await?
    .ensure_successful()?;

    Process::new(["git", "push", "origin", branch])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(())
}

#[laravel::test]
async fn a_rebase_against_a_non_default_base_branch(app: Application) -> laravel::Result<()> {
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

    common::seed_branch(&repository, "release").await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Based on release"), ("base_branch", "release")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();
    assert_eq!(change_request.base_branch, "release");

    // A non-conflicting change in the worktree.
    support::write_worktree_file(&change_request, "docs/notes.md", "fresh\n").await?;
    support::commit_worktree_as(&change_request, "the change", "Taylor", "taylor@kiln.test").await?;

    // The base branch (not the default branch) moves.
    push_commit_onto_branch(&repository, "release").await?;

    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&author)
        .await
        .assert_status(409);

    app.post(format!("/change-requests/{}/rebases", change_request.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let fast_forwardable = support::is_ancestor(repository.id, "release", &change_request.head_branch).await?;
    assert!(fast_forwardable, "the branch sits on the moved non-default base branch");

    Ok(())
}
