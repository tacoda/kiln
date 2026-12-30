use laravel::model::{create, update};
use laravel::process;
use laravel::process::Process;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use app::models::{Build, BuildStatus, Forge, JourneyEvent, Membership, Mirror, Repository, Role, User};
use app::support;
use app::workflows::SyncMirror;

mod common;

fn basic_header_for(value: &str) -> String {
    use base64::Engine;
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("taylor:{value}"))
    )
}

async fn member(repository: &Repository, name: &str, role: Role) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role,
    })
    .await?;

    Ok(user)
}

async fn journey_kinds(repository_id: u64) -> laravel::Result<Vec<String>> {
    let events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository_id))
        .get()
        .await?;

    Ok(events.into_iter().map(|event| event.kind).collect())
}

/// A receive-pack request body whose command updates `refname`.
fn receive_pack_body(refname: &str) -> Vec<u8> {
    let line = format!("{} {} {}\0report-status\n", "a".repeat(40), "b".repeat(40), refname);
    format!("{:04x}{line}0000", line.len() + 4).into_bytes()
}

#[laravel::test]
async fn admins_update_name_description_and_default_branch(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    common::seed_branch(&repository, "release").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([
            ("name", "kiln-renamed"),
            ("description", "the new description"),
            ("default_branch", "release"),
        ])
        .await
        .assert_redirect();

    let repository = Repository::find_or_fail(repository.id).await?;

    assert_eq!(repository.name, "kiln-renamed");
    assert_eq!(repository.description.as_deref(), Some("the new description"));
    assert_eq!(support::default_branch(repository.id).await?, "release");

    let kinds = journey_kinds(repository.id).await?;

    assert!(kinds.contains(&"repository.renamed".to_owned()), "{kinds:?}");
    assert!(
        kinds.contains(&"repository.description_changed".to_owned()),
        "{kinds:?}"
    );
    assert!(
        kinds.contains(&"repository.default_branch_changed".to_owned()),
        "{kinds:?}"
    );

    // A default branch that does not exist is refused, not guessed.
    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("default_branch", "nope")])
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn renames_validate_format_and_uniqueness(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("name", "bad name!")])
        .from(&format!("/repositories/{}", repository.id))
        .await
        .assert_invalid(&["name"]);

    // Another repository of the same owner with the target name clashes.
    create!(Repository {
        user: &owner,
        name: "taken",
        archived: false,
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("name", "taken")])
        .await
        .assert_status(409);

    // The owner's own current name is fine.
    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("name", "kiln-demo")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn an_admin_member_can_change_settings(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let admin = member(&repository, "Aaron", Role::Admin).await?;

    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&admin)
        .form([("description", "set by an admin member")])
        .await
        .assert_redirect();

    let repository = Repository::find_or_fail(repository.id).await?;
    assert_eq!(repository.description.as_deref(), Some("set by an admin member"));

    // But a non-admin still cannot enable mirrors or trigger syncs.
    let writer = member(&repository, "Wanda", Role::Write).await?;

    create!(Mirror {
        repository: &repository,
        forge: Forge::Github,
        remote: "github.com/acme/widgets".to_owned(),
        branch: "main".to_owned(),
        token: "secret-token".to_owned(),
        enabled: false,
        last_error: None,
    })
    .await?;

    app.post(format!("/repositories/{}/mirrors/enable", repository.id))
        .acting_as(&writer)
        .await
        .assert_status(403);

    app.post(format!("/repositories/{}/mirror-syncs", repository.id))
        .acting_as(&writer)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn admin_actions_require_admin(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let writer = member(&repository, "Wanda", Role::Write).await?;
    let reader = member(&repository, "Randy", Role::Read).await?;
    let stranger = create!(User {
        name: "Stranger",
        email: "stranger@example.com",
        password: "password",
    })
    .await?;

    for actor in [&writer, &reader, &stranger] {
        app.post(format!("/repositories/{}/settings", repository.id))
            .acting_as(actor)
            .form([("description", "nope")])
            .await
            .assert_status(403);

        app.post(format!("/repositories/{}/archive", repository.id))
            .acting_as(actor)
            .await
            .assert_status(403);

        app.post(format!("/repositories/{}/unarchive", repository.id))
            .acting_as(actor)
            .await
            .assert_status(403);

        app.post(format!("/repositories/{}/transfer", repository.id))
            .acting_as(actor)
            .form([("user_id", "2")])
            .await
            .assert_status(403);

        app.post(format!("/repositories/{}/delete", repository.id))
            .acting_as(actor)
            .form([("confirm", "kiln-demo")])
            .await
            .assert_status(403);

        app.post(format!("/repositories/{}/mirrors", repository.id))
            .acting_as(actor)
            .form([
                ("forge", "github"),
                ("remote", "github.com/acme/widgets"),
                ("token", "t"),
            ])
            .await
            .assert_status(403);

        app.delete(format!("/repositories/{}/mirrors", repository.id))
            .acting_as(actor)
            .await
            .assert_status(403);
    }

    Ok(())
}

#[laravel::test]
async fn archived_repositories_are_read_only(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    // An issue and an open change request to comment on / dispatch to.
    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&owner)
        .form([("title", "Before archiving")])
        .await
        .assert_redirect();

    let issue = app::models::Issue::first_where(app::models::Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Before archiving")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    app.post(format!("/repositories/{}/archive", repository.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let repository = Repository::find_or_fail(repository.id).await?;
    assert!(repository.archived);

    // The banner shows on the page.
    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("archived");

    // New change requests, issues, comments, runs, agent dispatch, and
    // branch writes are all refused with the reason.
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "While archived")])
        .await
        .assert_status(409);

    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&owner)
        .form([("title", "While archived")])
        .await
        .assert_status(409);

    app.post(format!("/issues/{}/comments", issue.id))
        .acting_as(&owner)
        .form([("body", "while archived")])
        .await
        .assert_status(409);

    app.post(format!("/change-requests/{}/comments", change_request.id))
        .acting_as(&owner)
        .form([("body", "while archived")])
        .await
        .assert_status(409);

    app.post(format!("/repositories/{}/workflow-runs", repository.id))
        .acting_as(&owner)
        .form([("workflow", ".kiln/workflows/ci.toml")])
        .await
        .assert_status(409);

    app.post(format!("/change-requests/{}/agent-runs", change_request.id))
        .acting_as(&owner)
        .form([("prompt", "do something")])
        .await
        .assert_status(409);

    app.post(format!("/repositories/{}/branches", repository.id))
        .acting_as(&owner)
        .form([("name", "while-archived"), ("start", "main")])
        .await
        .assert_status(409);

    // Landing, closing, and editing the change are refused too.
    app.post(format!("/change-requests/{}/lands", change_request.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    app.post(format!("/change-requests/{}/closes", change_request.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .form([("path", "README.md"), ("content", "nope")])
        .await
        .assert_status(409);

    // Sync now is refused as well.
    app.post(format!("/repositories/{}/mirror-syncs", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    // receive-pack is refused with a clear message, even before credentials.
    app.post(format!("/git/{}/git-receive-pack", repository.id))
        .await
        .assert_status(403)
        .assert_see("archived");

    app.get(format!("/git/{}/info/refs?service=git-receive-pack", repository.id))
        .await
        .assert_status(403);

    // Reading still works while archived.
    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    // Unarchiving reopens writes.
    app.post(format!("/repositories/{}/unarchive", repository.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "After unarchiving")])
        .await
        .assert_redirect();

    let kinds = journey_kinds(repository.id).await?;
    assert!(kinds.contains(&"repository.archived".to_owned()), "{kinds:?}");
    assert!(kinds.contains(&"repository.unarchived".to_owned()), "{kinds:?}");

    Ok(())
}

#[laravel::test]
async fn members_can_leave_but_the_owner_cannot(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;
    let leaver = member(&repository, "Lena", Role::Write).await?;

    app.post(format!("/repositories/{}/leave", repository.id))
        .acting_as(&leaver)
        .await
        .assert_redirect();

    assert!(
        Membership::query()
            .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(leaver.id))
            .first()
            .await?
            .is_none()
    );

    let kinds = journey_kinds(repository.id).await?;
    assert!(kinds.contains(&"member.left".to_owned()), "{kinds:?}");

    // The owner cannot leave without transferring first.
    app.post(format!("/repositories/{}/leave", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    // A non-member cannot leave either.
    let stranger = create!(User {
        name: "Stranger",
        email: "stranger@example.com",
        password: "password",
    })
    .await?;

    app.post(format!("/repositories/{}/leave", repository.id))
        .acting_as(&stranger)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn the_owner_transfers_ownership_to_an_admin_or_write_member(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;
    let admin = member(&repository, "Aaron", Role::Admin).await?;
    let reader = member(&repository, "Rita", Role::Read).await?;

    // Only the owner can transfer.
    let admin_id = admin.id.to_string();
    let reader_id = reader.id.to_string();

    app.post(format!("/repositories/{}/transfer", repository.id))
        .acting_as(&admin)
        .form([("user_id", admin_id.as_str())])
        .await
        .assert_status(409);

    // A read member is not an eligible target.
    app.post(format!("/repositories/{}/transfer", repository.id))
        .acting_as(&owner)
        .form([("user_id", reader_id.as_str())])
        .await
        .assert_status(409);

    app.post(format!("/repositories/{}/transfer", repository.id))
        .acting_as(&owner)
        .form([("user_id", admin_id.as_str())])
        .await
        .assert_redirect();

    let repository = Repository::find_or_fail(repository.id).await?;
    assert_eq!(repository.user_id, admin.id);

    let memberships = Membership::query()
        .filter(Membership::repository_id.eq(repository.id))
        .get()
        .await?;

    // The old owner stays on as an admin member; the new owner's
    // membership is gone because ownership is the access.
    let old_owner = memberships
        .iter()
        .find(|membership| membership.user_id == owner.id)
        .expect("the old owner keeps an admin membership");
    assert!(matches!(old_owner.role, Role::Admin));
    assert!(memberships.iter().all(|membership| membership.user_id != admin.id));

    // Owner-only actions follow the new owner: the old owner can no longer
    // transfer, the new owner can archive.
    app.post(format!("/repositories/{}/transfer", repository.id))
        .acting_as(&owner)
        .form([("user_id", admin_id.as_str())])
        .await
        .assert_status(409);

    app.post(format!("/repositories/{}/archive", repository.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let kinds = journey_kinds(repository.id).await?;
    assert!(kinds.contains(&"repository.transferred".to_owned()), "{kinds:?}");

    Ok(())
}

#[laravel::test]
async fn delete_requires_the_name_and_removes_rows_and_storage(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    create!(Mirror {
        repository: &repository,
        forge: Forge::Github,
        remote: "github.com/acme/widgets".to_owned(),
        branch: "main".to_owned(),
        token: "secret-token".to_owned(),
        enabled: true,
        last_error: None,
    })
    .await?;

    let mut build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "abc123def456".to_owned(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    let build_dir = support::build_dir(build.id);
    tokio::fs::create_dir_all(&build_dir).await?;

    let artifact_dir = support::artifact_store::root(build.id);
    tokio::fs::create_dir_all(&artifact_dir).await?;

    // A change request with its worktree and merge directories on disk.
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "Some change")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    let worktree_dir = support::worktree_dir(change_request.id);
    let merge_dir = support::merge_dir(change_request.id);
    tokio::fs::create_dir_all(&worktree_dir).await?;
    tokio::fs::create_dir_all(&merge_dir).await?;

    let repository_dir = support::repository_dir(repository.id);

    // The wrong confirmation name is refused and nothing is removed.
    app.post(format!("/repositories/{}/delete", repository.id))
        .acting_as(&owner)
        .form([("confirm", "not-the-name")])
        .await
        .assert_status(409);

    assert!(Repository::find(repository.id).await?.is_some());

    // A run still active blocks the deletion.
    update!(build {
        status: BuildStatus::Running
    })
    .await?;

    app.post(format!("/repositories/{}/delete", repository.id))
        .acting_as(&owner)
        .form([("confirm", repository.name.as_str())])
        .await
        .assert_status(409);

    assert!(Repository::find(repository.id).await?.is_some());

    update!(build {
        status: BuildStatus::Cancelled
    })
    .await?;

    app.post(format!("/repositories/{}/delete", repository.id))
        .acting_as(&owner)
        .form([("confirm", repository.name.as_str())])
        .await
        .assert_redirect();

    // The row, its relations, and the storage are gone.
    assert!(Repository::find(repository.id).await?.is_none());
    assert!(
        Mirror::query()
            .filter(Mirror::repository_id.eq(repository.id))
            .first()
            .await?
            .is_none()
    );
    assert!(
        JourneyEvent::query()
            .filter(JourneyEvent::repository_id.eq(repository.id))
            .first()
            .await?
            .is_none()
    );
    assert!(tokio::fs::metadata(&repository_dir).await.is_err());
    assert!(tokio::fs::metadata(&build_dir).await.is_err());
    assert!(tokio::fs::metadata(&artifact_dir).await.is_err());
    assert!(tokio::fs::metadata(&worktree_dir).await.is_err());
    assert!(tokio::fs::metadata(&merge_dir).await.is_err());

    Ok(())
}

#[laravel::test]
async fn mirrors_are_managed_from_settings_with_the_real_default_branch(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    common::seed_branch(&repository, "release").await?;

    let owner = repository.user().first_or_fail().await?;

    // Move the default branch; a new mirror then defaults to it.
    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("default_branch", "release")])
        .await
        .assert_redirect();

    app.post(format!("/repositories/{}/mirrors", repository.id))
        .acting_as(&owner)
        .form([
            ("forge", "github"),
            ("remote", "github.com/acme/widgets"),
            ("token", "secret-token"),
        ])
        .await
        .assert_redirect();

    let mirror = Mirror::first_where(Mirror::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(mirror.forge, Forge::Github);
    assert_eq!(mirror.remote, "github.com/acme/widgets");
    assert_eq!(mirror.branch, "release", "not the literal 'main'");
    assert!(mirror.enabled);
    assert_eq!(&*mirror.token, "secret-token");

    // A mirror synced from the old default follows a default-branch change.
    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("default_branch", "main")])
        .await
        .assert_redirect();

    let mirror = Mirror::find_or_fail(mirror.id).await?;
    assert_eq!(mirror.branch, "main", "the mirror followed the new default");

    // Back to release for the rest of the test.
    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("default_branch", "release")])
        .await
        .assert_redirect();

    // The page never serializes the token.
    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_dont_see("secret-token");

    // Editing with an empty token keeps the stored one.
    app.post(format!("/repositories/{}/mirrors", repository.id))
        .acting_as(&owner)
        .form([
            ("forge", "gitlab"),
            ("remote", "gitlab.com/acme/widgets"),
            ("branch", "main"),
            ("token", ""),
        ])
        .await
        .assert_redirect();

    let mirror = Mirror::find_or_fail(mirror.id).await?;
    assert_eq!(mirror.forge, Forge::Gitlab);
    assert_eq!(mirror.remote, "gitlab.com/acme/widgets");
    assert_eq!(mirror.branch, "main");
    assert_eq!(&*mirror.token, "secret-token", "an empty token keeps the stored one");

    // A new token replaces it without the old one being revealed.
    app.post(format!("/repositories/{}/mirrors", repository.id))
        .acting_as(&owner)
        .form([
            ("forge", "gitlab"),
            ("remote", "gitlab.com/acme/widgets"),
            ("token", "rotated-token"),
        ])
        .await
        .assert_redirect();

    let mirror = Mirror::find_or_fail(mirror.id).await?;
    assert_eq!(&*mirror.token, "rotated-token");

    // Disable and enable.
    app.delete(format!("/repositories/{}/mirrors", repository.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert!(!Mirror::find_or_fail(mirror.id).await?.enabled);

    app.post(format!("/repositories/{}/mirrors/enable", repository.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert!(Mirror::find_or_fail(mirror.id).await?.enabled);

    let kinds = journey_kinds(repository.id).await?;
    for kind in ["mirror.added", "mirror.updated", "mirror.disabled", "mirror.enabled"] {
        assert!(kinds.contains(&kind.to_owned()), "{kinds:?}");
    }

    Ok(())
}

#[laravel::test]
async fn sync_now_starts_a_sync_and_the_workflow_records_status_and_failure(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    let mirror = create!(Mirror {
        repository: &repository,
        forge: Forge::Github,
        remote: "github.com/acme/widgets".to_owned(),
        branch: "main".to_owned(),
        token: "secret-token".to_owned(),
        enabled: true,
        last_error: None,
    })
    .await?;

    // "Sync now" kicks the workflow.
    let workflows = laravel::workflow::fake();

    app.post(format!("/repositories/{}/mirror-syncs", repository.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    workflows.assert_started::<SyncMirror>();

    // A successful sync records the time and clears any old error.
    let mut mirror = mirror;
    update!(mirror {
        last_error: Some("previous failure".to_owned()),
    })
    .await?;

    // One fake for both runs: the first push succeeds, every later one
    // fails, so the second run exhausts its catch-up retries.
    let attempts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = attempts.clone();

    let _processes = process::fake().with("git *", move |_invocation: &process::Invocation| {
        if counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            process::result().output("")
        } else {
            process::result().exit_code(128)
        }
    });

    let run = app.workflow(SyncMirror { mirror_id: mirror.id }).await;
    run.assert_completed();

    let mirror = Mirror::find_or_fail(mirror.id).await?;
    assert!(mirror.last_synced_at.is_some());
    assert!(mirror.last_error.is_none());

    // A failed sync keeps the catch-up retries and records the error.
    let run = app.workflow(SyncMirror { mirror_id: mirror.id }).await;
    run.assert_retrying("push mirror");

    for span in [2.minutes(), 20.minutes(), 2.hours(), 7.hours()] {
        app.travel(span);
        run.advance().await;
    }

    run.assert_failed();

    let mirror = Mirror::find_or_fail(mirror.id).await?;
    assert!(mirror.last_error.is_some(), "the failure is recorded inline");

    let kinds = journey_kinds(repository.id).await?;
    assert!(kinds.contains(&"mirror.synced".to_owned()), "{kinds:?}");
    assert!(kinds.contains(&"mirror.sync_failed".to_owned()), "{kinds:?}");

    Ok(())
}

#[laravel::test]
async fn a_default_branch_change_keeps_push_protection_over_the_hook_and_http(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    common::seed_branch(&repository, "release").await?;

    support::install_default_branch_hook(repository.id).await?;

    let mut owner = repository.user().first_or_fail().await?;
    update!(owner {
        git_token_hash: support::git_token_hash("kiln_git_test_token"),
    })
    .await?;

    let work = common::work_dir(repository.id);
    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    async fn git(work: &str, args: &[&str]) -> laravel::Result<process::ProcessResult> {
        Process::new(
            ["git", "-C", work]
                .into_iter()
                .chain(args.iter().copied())
                .collect::<Vec<_>>(),
        )
        .run()
        .await
    }

    git(&work, &["clone", &support::repository_dir(repository.id), "."]).await?;
    tokio::fs::write(format!("{work}/README.md"), "# change\n").await?;
    git(&work, &["add", "-A"]).await?;
    git(
        &work,
        &[
            "-c",
            "user.email=taylor@example.com",
            "-c",
            "user.name=Taylor",
            "commit",
            "-m",
            "a change",
        ],
    )
    .await?;

    // Direct push to the current default is refused by the server hook.
    let push = git(&work, &["push", "origin", "HEAD:main"]).await?;
    assert!(!push.successful(), "the hook refuses the default-branch push");
    assert!(support::head_sha(repository.id, "main").await?.is_some());

    // Change the default branch through the settings endpoint.
    app.post(format!("/repositories/{}/settings", repository.id))
        .acting_as(&owner)
        .form([("default_branch", "release")])
        .await
        .assert_redirect();

    assert_eq!(support::default_branch(repository.id).await?, "release");

    // The hook now guards the new default; the old default accepts pushes.
    let push = git(&work, &["push", "origin", "HEAD:release"]).await?;
    assert!(!push.successful(), "the new default is protected");

    let push = git(&work, &["push", "origin", "HEAD:main"]).await?;
    assert!(push.successful(), "a non-default branch still accepts pushes");

    tokio::fs::remove_dir_all(&work).await.ok();

    // Over git HTTP the same refusal holds for the new default.
    let body = receive_pack_body("refs/heads/release");

    app.post(format!("/git/{}/git-receive-pack", repository.id))
        .header("authorization", basic_header_for("kiln_git_test_token"))
        .body(body)
        .await
        .assert_status(403)
        .assert_see("direct pushes to release (the default branch) are disabled");

    Ok(())
}
