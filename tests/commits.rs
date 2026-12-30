use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ChangeRequest, Membership, Role, User};
use app::support;

mod common;

/// The commits list on a ref shows recent commits with authors, newest
/// first, and links to the commit pages.
#[laravel::test]
async fn the_commits_list_shows_recent_commits_on_a_ref_with_authors(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    let head = support::head_sha(repository.id, "main").await?.unwrap();

    app.get(format!("/repositories/{}/commits/main", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Index")
        .equals("branch", "main")
        // merge side, side work, bump the version, the root commit
        .has_count("commits", 4)
        .equals("commits.0.sha", head)
        .equals("commits.0.subject", "merge side")
        .equals("commits.0.author", "Taylor")
        .equals("commits.1.subject", "side work")
        .equals("commits.1.author", "Ada")
        .equals("commits.2.subject", "bump the version")
        .equals("commits.2.email", "ada@example.com")
        .equals("commits.3.subject", "the root commit")
        .has_count("branches", 3);

    // Slash-named branches round-trip.
    app.get(format!(
        "/repositories/{}/commits/{}",
        repository.id, "feature%2Frename"
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("branch", "feature/rename")
    .has_count("commits", 3)
    .equals("commits.0.subject", "rename the file");

    // A ref that does not exist is a clean refusal.
    app.get(format!("/repositories/{}/commits/ghost", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409)
        .assert_see("does not exist");

    Ok(())
}

/// The commit page shows metadata and the diff against the parent; the root
/// commit diffs against the empty tree and a merge against its first parent.
#[laravel::test]
async fn the_commit_page_shows_metadata_and_the_parent_diff(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    let commits = support::list_commits(repository.id, "main", 100).await?;
    let merge = &commits[0];
    let root = &commits[commits.len() - 1];
    let bump = &commits[2];

    // A normal commit: metadata plus the diff against its parent.
    app.get(format!("/repositories/{}/commit/{}", repository.id, bump.sha))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Show")
        .equals("commit.sha", bump.sha.clone())
        .equals("commit.subject", "bump the version")
        .equals("commit.author", "Ada")
        .equals("commit.email", "ada@example.com")
        .equals("commit.parents", vec![root.sha.clone()])
        .equals("is_merge", false)
        .has_count("diff", 2)
        .equals("diff.0.path", "NOTES.md")
        .equals("diff.1.path", "src/main.rs");

    // The root commit has no parent and diffs against the empty tree: every
    // file shows as added, the binary as a binary marker.
    app.get(format!("/repositories/{}/commit/{}", repository.id, root.sha))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Show")
        .equals("commit.author", "Taylor")
        .has_count("commit.parents", 0)
        // README.md, docs/guide.md, src/main.rs, src/lib.rs, assets/logo.png,
        // my file.txt, café.md, big.txt — the root predates NOTES.md.
        .has_count("diff", 8)
        .equals("diff.1.path", "assets/logo.png")
        .equals("diff.5.path", "my file.txt");

    // A merge commit diffs against its first parent without breaking.
    app.get(format!("/repositories/{}/commit/{}", repository.id, merge.sha))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Commits/Show")
        .equals("is_merge", true)
        .has_count("commit.parents", 2)
        .has_count("diff", 1)
        .equals("diff.0.path", "SIDE.md");

    // Unknown or malformed SHAs are clean refusals.
    app.get(format!("/repositories/{}/commit/{}", repository.id, "0".repeat(40)))
        .acting_as(&owner)
        .await
        .assert_status(409)
        .assert_see("does not exist");

    app.get(format!("/repositories/{}/commit/notasha", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    Ok(())
}

/// The branch page lists the recent commits on the ref, linked to their
/// commit pages.
#[laravel::test]
async fn the_branch_page_lists_recent_commits(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    app.get(format!(
        "/repositories/{}/branches/{}",
        repository.id, "feature%2Frename"
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .component("Branches/Show")
    .equals("branch", "feature/rename")
    .has_count("recent_commits", 3)
    .equals("recent_commits.0.subject", "rename the file")
    .equals("recent_commits.0.author", "Ada")
    // The commits ahead of the default branch still link too.
    .has_count("commits", 1);

    Ok(())
}

/// The change-request page lists its commits from base to head, with authors.
#[laravel::test]
async fn the_change_request_page_lists_its_commits_with_authors(app: Application) -> laravel::Result<()> {
    let (repository, _owner) = common::seed_code_repository().await?;

    let author = create!(User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "A browsable change")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // Two commits on the change branch, as the browser would make them.
    support::write_worktree_file(&change_request, "docs/notes.md", "one\n").await?;
    support::commit_worktree_as(&change_request, "first note", "Abigail", "abigail@example.com").await?;
    support::write_worktree_file(&change_request, "docs/notes.md", "one\ntwo\n").await?;
    support::commit_worktree_as(&change_request, "second note", "Abigail", "abigail@example.com").await?;

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ChangeRequests/Show")
        .has_count("commits", 2)
        .equals("commits.0.subject", "second note")
        .equals("commits.0.author", "Abigail")
        .equals("commits.0.email", "abigail@example.com")
        .equals("commits.1.subject", "first note");

    Ok(())
}

/// The commit views enforce RepositoryPolicy::view.
#[laravel::test]
async fn commit_views_enforce_the_view_permission(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    let stranger = create!(User {
        name: "Mallory".to_owned(),
        email: "mallory@example.com".to_owned(),
        password: "password",
    })
    .await?;

    let head = support::head_sha(repository.id, "main").await?.unwrap();

    app.get(format!("/repositories/{}/commits/main", repository.id))
        .acting_as(&stranger)
        .await
        .assert_status(403);

    app.get(format!("/repositories/{}/commit/{head}", repository.id))
        .acting_as(&stranger)
        .await
        .assert_status(403);

    app.get(format!("/repositories/{}/commits/main", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}
