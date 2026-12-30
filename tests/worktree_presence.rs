use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ChangeRequest, Membership, Role};
use app::support;

mod common;

async fn open_change_request(
    app: &laravel::Application,
    repository: &app::models::Repository,
    user: &app::models::User,
) -> laravel::Result<ChangeRequest> {
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(user)
        .form([("title", "Shared worktree")])
        .await
        .assert_redirect();

    Ok(
        ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap(),
    )
}

async fn write_member(
    repository: &app::models::Repository,
    name: &str,
    email: &str,
) -> laravel::Result<app::models::User> {
    let user = create!(app::models::User {
        name: name.to_owned(),
        email: email.to_owned(),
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

#[laravel::test]
async fn heartbeats_list_active_viewers_and_expired_viewers_are_gone(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let other = write_member(&repository, "Abigail", "abigail@example.com").await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    // No heartbeats yet: the list is empty, not an error.
    let response = app
        .get(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&owner)
        .await;

    response.assert_ok().assert_json_path("viewers", serde_json::json!([]));

    // Both people heartbeat: both are present.
    app.post(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("ok", true);

    app.post(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&other)
        .await
        .assert_ok();

    let response = app
        .get(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let viewers = response.json()["viewers"].as_array().unwrap().clone();
    let names: Vec<&str> = viewers.iter().filter_map(|v| v["name"].as_str()).collect();
    assert!(names.contains(&"Taylor"), "viewers: {names:?}");
    assert!(names.contains(&"Abigail"), "viewers: {names:?}");

    // Past the ~30s TTL the viewer is gone — no ghost, using an explicit clock.
    app.travel(31.seconds());

    let response = app
        .get(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&owner)
        .await;

    response.assert_ok().assert_json_path("viewers", serde_json::json!([]));

    // A fresh heartbeat brings the viewer back.
    app.post(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&other)
        .await
        .assert_ok();

    let response = app
        .get(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&owner)
        .await;

    let viewers = response.json()["viewers"].as_array().unwrap().clone();
    assert_eq!(viewers.len(), 1);
    assert_eq!(viewers[0]["name"].as_str().unwrap(), "Abigail");

    Ok(())
}

#[laravel::test]
async fn the_files_page_carries_presence_and_last_writer_props(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let other = write_member(&repository, "Abigail", "abigail@example.com").await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    // Abigail looks at the worktree; Taylor saves a file.
    app.post(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&other)
        .await
        .assert_ok();

    let version = app
        .get(format!(
            "/change-requests/{}/files/content?path=README.md",
            change_request.id
        ))
        .acting_as(&owner)
        .await
        .assert_ok()
        .json()["version"]
        .as_str()
        .unwrap()
        .to_owned();

    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "README.md", "content": "# kiln\n\nedited by Taylor\n", "version": version }))
        .await
        .assert_ok();

    // The page props carry the viewer and the last-writer entry.
    app.get(format!("/change-requests/{}/files", change_request.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""presence":[{"id":"#)
        .assert_see("Abigail")
        .assert_see(r#""last_writers":{"README.md":{"writer":"Taylor""#);

    // After expiry the page no longer lists the ghost viewer.
    app.travel(31.seconds());

    app.get(format!("/change-requests/{}/files", change_request.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""presence":[]"#);

    // A viewer without repository access cannot read presence.
    let stranger = create!(app::models::User {
        name: "Eve".to_owned(),
        email: "eve@example.com".to_owned(),
        password: "password",
    })
    .await?;

    app.get(format!("/change-requests/{}/files/presence", change_request.id))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_deleted_file_loses_its_last_writer_row(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    app.post(format!("/change-requests/{}/files/new", change_request.id))
        .acting_as(&owner)
        .form([("path", "notes.txt")])
        .await
        .assert_redirect();

    let version = app
        .get(format!(
            "/change-requests/{}/files/content?path=notes.txt",
            change_request.id
        ))
        .acting_as(&owner)
        .await
        .assert_ok()
        .json()["version"]
        .as_str()
        .unwrap()
        .to_owned();

    app.post(format!("/change-requests/{}/files/delete", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "notes.txt", "version": version }))
        .await
        .assert_ok();

    let remaining = app::models::WorktreeFileEdit::query()
        .filter(app::models::WorktreeFileEdit::change_request_id.eq(change_request.id))
        .filter(app::models::WorktreeFileEdit::path.eq("notes.txt"))
        .first()
        .await?;

    assert!(remaining.is_none(), "the deleted file's last-writer row is gone");

    Ok(())
}

#[laravel::test]
async fn a_vanished_file_is_a_conflict_too(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    let version = app
        .get(format!(
            "/change-requests/{}/files/content?path=README.md",
            change_request.id
        ))
        .acting_as(&owner)
        .await
        .assert_ok()
        .json()["version"]
        .as_str()
        .unwrap()
        .to_owned();

    // The file is deleted outside the editor.
    support::delete_worktree_file(&change_request, "README.md").await?;

    let refused = app
        .post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "README.md", "content": "editor bytes\n", "version": version }))
        .await;

    refused.assert_status(409).assert_json_path("conflict", true);
    assert!(refused.json()["current_version"].is_null());

    let message = refused.json()["message"].as_str().unwrap().to_owned();
    assert!(message.contains("no longer exists"), "message: {message}");

    Ok(())
}
