use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, ChangeRequest, ChangeRequestState, JourneyEvent, Membership, Role, User};
use app::support;

mod common;

async fn write_member(repository: &app::models::Repository, name: &str) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role: Role::Write,
    })
    .await?;

    Ok(user)
}

async fn read_member(repository: &app::models::Repository, name: &str) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role: Role::Read,
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn the_branches_tab_lists_every_branch_with_progress_runs_and_cr_links(app: Application) -> laravel::Result<()> {
    let (repository, default_sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch(&repository, "feature/one").await?;

    let head = support::head_sha(repository.id, "feature/one").await?.unwrap();

    create!(Build {
        repository: &repository,
        branch: "feature/one".to_owned(),
        sha: head.clone(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        workflow_path: None,
        workflow_name: None,
        concurrency_group: None,
        inputs: None,
    })
    .await?;

    let author = write_member(&repository, "Abigail").await?;

    create!(ChangeRequest {
        repository: &repository,
        user_id: author.id,
        number: 1,
        title: "The feature".to_owned(),
        body: None,
        head_branch: "feature/one".to_owned(),
        base_branch: "main".to_owned(),
        state: ChangeRequestState::Open,
    })
    .await?;

    let owner = repository.user().first_or_fail().await?;

    app.get(format!("/repositories/{}?tab=branches", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .has_count("branches", 2)
        // Default branch first, then recent activity.
        .equals("branches.0.name", "main")
        .equals("branches.0.is_default", true)
        .equals("branches.1.name", "feature/one")
        .equals("branches.1.is_default", false)
        .equals("branches.1.ahead", 1)
        .equals("branches.1.behind", 0)
        .equals("branches.1.sha", head.as_str())
        .equals("branches.1.latest_run.status", "succeeded")
        .equals("branches.1.change_requests.0.number", 1)
        .equals("branches.1.change_requests.0.state", "open");

    assert_eq!(support::head_sha(repository.id, "main").await?, Some(default_sha));

    Ok(())
}

#[laravel::test]
async fn branch_detail_shows_commits_files_diff_runs_and_change_requests(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(&repository, "feature/two", &[("src/new.txt", "hello\n")]).await?;

    let head = support::head_sha(repository.id, "feature/two").await?.unwrap();

    create!(Build {
        repository: &repository,
        branch: "feature/two".to_owned(),
        sha: head.clone(),
        status: BuildStatus::Failed,
        trigger: "push".to_owned(),
        workflow_path: None,
        workflow_name: None,
        concurrency_group: None,
        inputs: None,
    })
    .await?;

    let author = write_member(&repository, "Abigail").await?;

    create!(ChangeRequest {
        repository: &repository,
        user_id: author.id,
        number: 1,
        title: "Two".to_owned(),
        body: None,
        head_branch: "feature/two".to_owned(),
        base_branch: "main".to_owned(),
        state: ChangeRequestState::Open,
    })
    .await?;

    let owner = repository.user().first_or_fail().await?;

    app.get(format!(
        "/repositories/{}/branches/{}",
        repository.id,
        urlencoding_encode("feature/two")
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_see(r#""clone_url":""#)
    .assert_inertia()
    .component("Branches/Show")
    .equals("branch", "feature/two")
    .equals("is_default", false)
    .equals("default", "main")
    .equals("ahead", 1)
    .equals("behind", 0)
    .has_count("commits", 1)
    .equals("commits.0.subject", "feature/two")
    // README.md from the seed plus the new file.
    .has_count("files", 2)
    // The diff against main adds the new file.
    .has_count("diff", 1)
    .equals("diff.0.path", "src/new.txt")
    .has_count("runs", 1)
    .equals("runs.0.status", "failed")
    .has_count("change_requests", 1)
    .equals("change_requests.0.head_branch", "feature/two");

    Ok(())
}

/// Branch names with slashes round-trip through URLs, encoded or raw.
#[laravel::test]
async fn slash_named_branches_round_trip_through_urls(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch(&repository, "feature/nested/name").await?;

    let owner = repository.user().first_or_fail().await?;

    for path in [
        format!("/repositories/{}/branches/feature/nested/name", repository.id),
        format!(
            "/repositories/{}/branches/{}",
            repository.id,
            urlencoding_encode("feature/nested/name")
        ),
    ] {
        app.get(path)
            .acting_as(&owner)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Branches/Show")
            .equals("branch", "feature/nested/name");
    }

    Ok(())
}

fn urlencoding_encode(value: &str) -> String {
    let mut out = String::new();

    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }

    out
}

#[laravel::test]
async fn write_members_create_branches_and_invalid_names_are_refused(app: Application) -> laravel::Result<()> {
    let (repository, default_sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = write_member(&repository, "Abigail").await?;

    app.post(format!("/repositories/{}/branches", repository.id))
        .acting_as(&author)
        .form([("name", "feature/new"), ("start", "main")])
        .await
        .assert_redirect();

    assert_eq!(
        support::head_sha(repository.id, "feature/new").await?,
        Some(default_sha)
    );

    let event = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id) & JourneyEvent::kind.eq("branch.created"))
        .first()
        .await?
        .unwrap();

    assert!(event.summary.contains("feature/new"));

    // git ref rules: each of these is refused with a clear message.
    for bad in [
        "bad name",
        "a..b",
        "-leading-dash",
        "a@{1}",
        "ends.lock",
        "trailing/",
        "@",
        "HEAD",
        ".hidden/x",
        "ctrl\u{7}char",
        "question?",
    ] {
        app.post(format!("/repositories/{}/branches", repository.id))
            .acting_as(&author)
            .form([("name", bad), ("start", "main")])
            .await
            .assert_status(409)
            .assert_see("branch name");
    }

    // A duplicate is refused clearly.
    app.post(format!("/repositories/{}/branches", repository.id))
        .acting_as(&author)
        .form([("name", "feature/new"), ("start", "main")])
        .await
        .assert_status(409)
        .assert_see("already exists");

    // An unknown start point is refused.
    app.post(format!("/repositories/{}/branches", repository.id))
        .acting_as(&author)
        .form([("name", "feature/other"), ("start", "no-such-ref")])
        .await
        .assert_status(409)
        .assert_see("not a branch or commit");

    Ok(())
}

#[laravel::test]
async fn read_members_see_branches_but_cannot_mutate(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch(&repository, "feature/one").await?;

    let reader = read_member(&repository, "Riley").await?;

    app.get(format!("/repositories/{}?tab=branches", repository.id))
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("branches", 2);

    app.get(format!("/repositories/{}/branches/feature%2Fone", repository.id))
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Branches/Show")
        .equals("can_write", false);

    app.post(format!("/repositories/{}/branches", repository.id))
        .acting_as(&reader)
        .form([("name", "feature/nope"), ("start", "main")])
        .await
        .assert_status(403);

    app.delete(format!("/repositories/{}/branches/feature%2Fone", repository.id))
        .acting_as(&reader)
        .await
        .assert_status(403);

    assert!(support::branch_exists(repository.id, "feature/one").await?);

    Ok(())
}

#[laravel::test]
async fn delete_branch_guards_default_open_cr_and_unmerged_commits(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = write_member(&repository, "Abigail").await?;

    // The default branch is protected.
    app.delete(format!("/repositories/{}/branches/main", repository.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("default branch");

    // An open change request on the branch blocks deletion.
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Guarded")])
        .await
        .assert_redirect();

    app.delete(format!("/repositories/{}/branches/change%2F1", repository.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("close or land it first");

    // Unmerged commits require the count as confirmation.
    common::seed_branch(&repository, "feature/unmerged").await?;

    app.delete(format!("/repositories/{}/branches/feature%2Funmerged", repository.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("1 commit(s)");

    app.delete(format!("/repositories/{}/branches/feature%2Funmerged", repository.id))
        .acting_as(&author)
        .form([("confirm_ahead", "2")])
        .await
        .assert_status(409);

    app.delete(format!("/repositories/{}/branches/feature%2Funmerged", repository.id))
        .acting_as(&author)
        .form([("confirm_ahead", "1")])
        .await
        .assert_redirect();

    assert!(!support::branch_exists(repository.id, "feature/unmerged").await?);

    // A merged branch (no commits ahead) deletes without confirmation.
    app.post(format!("/repositories/{}/branches", repository.id))
        .acting_as(&author)
        .form([("name", "feature/merged"), ("start", "main")])
        .await
        .assert_redirect();

    app.delete(format!("/repositories/{}/branches/feature%2Fmerged", repository.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert!(!support::branch_exists(repository.id, "feature/merged").await?);

    let event = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id) & JourneyEvent::kind.eq("branch.deleted"))
        .first()
        .await?
        .unwrap();

    assert!(event.summary.contains("feature/"));

    Ok(())
}

#[laravel::test]
async fn deleting_a_branch_removes_its_attached_worktree(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let author = write_member(&repository, "Abigail").await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Worktree cleanup")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    let worktree = support::worktree_dir(change_request.id);

    assert!(tokio::fs::metadata(&worktree).await.is_ok());

    // Close the request in the database only, leaving the worktree attached,
    // so the delete path has to clean it up.
    let mut change_request = change_request;

    update!(change_request {
        state: ChangeRequestState::Closed,
    })
    .await?;

    app.delete(format!("/repositories/{}/branches/change%2F1", repository.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    assert!(!support::branch_exists(repository.id, "change/1").await?);
    assert!(tokio::fs::metadata(&worktree).await.is_err());

    Ok(())
}

#[laravel::test]
async fn a_branch_deleted_between_list_and_click_is_a_clean_refusal(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.get(format!("/repositories/{}/branches/ghost", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409)
        .assert_see("does not exist");

    let author = write_member(&repository, "Abigail").await?;

    app.delete(format!("/repositories/{}/branches/ghost", repository.id))
        .acting_as(&author)
        .await
        .assert_status(409)
        .assert_see("does not exist");

    Ok(())
}

#[laravel::test]
async fn the_lease_refuses_a_concurrent_push_instead_of_dropping_it(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch(&repository, "feature/lease").await?;

    let stale = "1".repeat(40);

    let result = support::delete_branch_lease(repository.id, "feature/lease", &stale).await;

    assert!(result.is_err());
    assert!(support::branch_exists(repository.id, "feature/lease").await?);

    let head = support::head_sha(repository.id, "feature/lease").await?.unwrap();

    support::delete_branch_lease(repository.id, "feature/lease", &head).await?;

    assert!(!support::branch_exists(repository.id, "feature/lease").await?);

    Ok(())
}

#[laravel::test]
async fn an_empty_repository_shows_an_honest_empty_branch_list(app: Application) -> laravel::Result<()> {
    let owner = create!(User {
        name: "Taylor".to_owned(),
        email: "taylor@example.com".to_owned(),
        password: "password",
    })
    .await?;

    let repository = create!(app::models::Repository {
        archived: false,
        user: &owner,
        name: "empty".to_owned(),
        commands: (laravel::db::Json(vec!["echo hi".to_owned()])),
    })
    .await?;

    support::create_repository(repository.id).await?;

    app.get(format!("/repositories/{}?tab=branches", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .has_count("branches", 0);

    Ok(())
}

#[laravel::test]
async fn a_branch_opens_a_change_request_prefilled_with_head_and_base(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch(&repository, "feature/cr").await?;

    let author = write_member(&repository, "Abigail").await?;

    app.post(format!("/repositories/{}/branch-change-requests", repository.id))
        .acting_as(&author)
        .form([("branch", "feature/cr"), ("title", "From the branch")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(change_request.head_branch, "feature/cr");
    assert_eq!(change_request.base_branch, "main");
    assert_eq!(change_request.state, ChangeRequestState::Open);

    // The worktree is attached to the existing branch.
    assert!(
        tokio::fs::metadata(support::worktree_dir(change_request.id))
            .await
            .is_ok()
    );

    // Opening again on the same branch returns the existing request.
    app.post(format!("/repositories/{}/branch-change-requests", repository.id))
        .acting_as(&author)
        .form([("branch", "feature/cr"), ("title", "Duplicate")])
        .await
        .assert_redirect();

    assert_eq!(
        ChangeRequest::query()
            .filter(ChangeRequest::repository_id.eq(repository.id))
            .get()
            .await?
            .len(),
        1
    );

    Ok(())
}

#[laravel::test]
async fn branch_name_validation_matches_git_check_ref_format(app: Application) -> laravel::Result<()> {
    let _ = app;

    for good in ["main", "feature/x", "release-1.0", "a.b.c", "fix_underscore"] {
        assert!(support::validate_branch_name(good).is_ok(), "{good} should be valid");
    }

    for bad in [
        "",
        "@",
        "HEAD",
        "-dash",
        "a..b",
        "a@{b",
        "a b",
        "a~b",
        "a^b",
        "a:b",
        "a?b",
        "a*b",
        "a[b",
        "a\\b",
        "a\u{7f}b",
        "/lead",
        "trail/",
        "trail.",
        "trail.lock",
        ".component",
        "a/.b",
    ] {
        assert!(support::validate_branch_name(bad).is_err(), "{bad:?} should be invalid");
    }

    // Cross-check against git itself.
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    for name in ["ok-name", "bad..name", "bad name", "-bad"] {
        let accepted = support::validate_branch_name(name).is_ok();
        let git_accepts = std::process::Command::new("git")
            .args(["check-ref-format", "--branch", name])
            .current_dir(support::repository_dir(repository.id))
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);

        assert_eq!(accepted, git_accepts, "mismatch for {name:?}");
    }

    Ok(())
}
