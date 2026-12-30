use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Membership, Role, User};
use app::support;

mod common;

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

fn encode(value: &str) -> String {
    let mut out = String::new();

    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }

    out
}

/// The Code tab on the repository page shows the default branch's root tree.
#[laravel::test]
async fn the_code_tab_shows_the_default_branch_tree(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    app.get(format!("/repositories/{}?tab=code", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .equals("code.ref", "main")
        // README.md, NOTES.md, SIDE.md, big.txt, café.md, my file.txt,
        // assets/, docs/, src/.
        .has_count("code.entries", 9);

    Ok(())
}

/// The deep-linkable code root and directory navigation with breadcrumbs.
#[laravel::test]
async fn code_deep_links_walk_directories_with_breadcrumbs(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    app.get(format!("/repositories/{}/code", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Code/Show")
        .equals("branch", "main")
        .equals("path", "")
        .has_count("entries", 9)
        .has_count("breadcrumbs", 1);

    app.get(format!("/repositories/{}/code/docs", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Code/Show")
        .equals("path", "docs")
        .has_count("entries", 1)
        .equals("entries.0.path", "docs/guide.md")
        .has_count("breadcrumbs", 2)
        .equals("breadcrumbs.1.name", "docs")
        .equals("breadcrumbs.1.path", "docs");

    app.get(format!("/repositories/{}/code/src", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("entries", 2);

    Ok(())
}

/// The file viewer: text with line numbers, markdown, image, binary, and the
/// size guard on a huge text file.
#[laravel::test]
async fn the_file_viewer_handles_text_markdown_image_binary_and_oversized(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    // A text file renders its lines for the viewer.
    app.get(format!("/repositories/{}/code/src/main.rs", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Code/Show")
        .equals("file.path", "src/main.rs")
        .equals("file.binary", false)
        .equals("file.too_large", false)
        .has_count("file.lines", 3)
        .equals("file.lines.1", "    println!(\"v2\");")
        // The containing directory's entries ride along.
        .has_count("entries", 2);

    // Markdown is flagged for the preview toggle.
    app.get(format!("/repositories/{}/code/README.md", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("file.is_markdown", true)
        .equals("file.is_image", false);

    // An image is flagged for the inline preview.
    app.get(format!("/repositories/{}/code/assets/logo.png", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("file.is_image", true)
        .equals("file.binary", true)
        .equals("file.lines", serde_json::Value::Null);

    // A binary file is flagged binary, with a download URL.
    app.get(format!("/repositories/{}/code/assets/logo.png", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("raw=1");

    // A huge text file gets the size guard: no inline content, a download.
    app.get(format!("/repositories/{}/code/big.txt", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("raw=1")
        .assert_inertia()
        .equals("file.too_large", true)
        .equals("file.lines", serde_json::Value::Null);

    // Names with a space or non-ASCII characters round-trip through URLs.
    app.get(format!(
        "/repositories/{}/code/{}",
        repository.id,
        encode("my file.txt")
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("file.path", "my file.txt");

    app.get(format!("/repositories/{}/code/{}", repository.id, encode("café.md")))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("file.path", "café.md");

    Ok(())
}

/// `?raw=1` downloads the file's bytes as an attachment.
#[laravel::test]
async fn raw_downloads_the_blob_bytes(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    app.get(format!("/repositories/{}/code/assets/logo.png?raw=1", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "attachment")
        .assert_header_contains("content-disposition", "logo.png")
        .assert_header("content-type", "image/png")
        .assert_see("PNG");

    app.get(format!("/repositories/{}/code/src/main.rs?raw=1", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "main.rs")
        .assert_see("println!");

    Ok(())
}

/// Another branch's tree is browsable through `?ref=`.
#[laravel::test]
async fn branches_are_selectable_in_the_code_view(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    // The rename branch shows the renamed file and not the old name.
    app.get(format!("/repositories/{}/code?ref=feature%2Frename", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("renamed file.txt")
        .assert_dont_see("my file.txt")
        .assert_inertia()
        .component("Code/Show")
        .equals("branch", "feature/rename")
        .has_count("branches", 3);

    // A file only on the rename branch opens at that ref.
    app.get(format!(
        "/repositories/{}/code/{}?ref=feature%2Frename",
        repository.id,
        encode("renamed file.txt")
    ))
    .acting_as(&owner)
    .await
    .assert_ok()
    .assert_inertia()
    .equals("file.path", "renamed file.txt");

    Ok(())
}

/// Missing paths and refs are clean refusals, never 500s.
#[laravel::test]
async fn missing_paths_and_refs_are_clean_refusals(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    app.get(format!("/repositories/{}/code/nope.txt", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409)
        .assert_see("does not exist");

    app.get(format!("/repositories/{}/code/docs/nope", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409)
        .assert_see("does not exist");

    app.get(format!("/repositories/{}/code?ref=ghost", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409)
        .assert_see("does not exist");

    // A ref that would be a git option is refused, not passed through.
    app.get(format!("/repositories/{}/code?ref=-rf", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    Ok(())
}

/// Path traversal is rejected before git runs.
#[laravel::test]
async fn path_traversal_is_rejected(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    for path in [
        "%2E%2E",
        "docs%2F%2E%2E%2FREADME.md",
        "%2Fetc%2Fpasswd",
        "a%2F..%2F..%2Fb",
    ] {
        app.get(format!("/repositories/{}/code/{path}", repository.id))
            .acting_as(&owner)
            .await
            .assert_status(400);
    }

    app.get(format!("/repositories/{}/code?ref=..%2F..%2Fetc", repository.id))
        .acting_as(&owner)
        .await
        .assert_status(409);

    Ok(())
}

/// The code views enforce RepositoryPolicy::view: strangers get 403, read
/// members can browse.
#[laravel::test]
async fn code_views_enforce_the_view_permission(app: Application) -> laravel::Result<()> {
    let (repository, owner) = common::seed_code_repository().await?;

    let stranger = create!(User {
        name: "Mallory".to_owned(),
        email: "mallory@example.com".to_owned(),
        password: "password",
    })
    .await?;

    for path in [
        format!("/repositories/{}?tab=code", repository.id),
        format!("/repositories/{}/code", repository.id),
        format!("/repositories/{}/code/src", repository.id),
        format!("/repositories/{}/code/README.md", repository.id),
        format!("/repositories/{}/code/README.md?raw=1", repository.id),
    ] {
        app.get(&path).acting_as(&stranger).await.assert_status(403);
    }

    let reader = read_member(&repository, "Riley").await?;

    for path in [
        format!("/repositories/{}/code", repository.id),
        format!("/repositories/{}/code/docs", repository.id),
        format!("/repositories/{}/code/README.md", repository.id),
        format!("/repositories/{}/code/README.md?raw=1", repository.id),
    ] {
        app.get(&path).acting_as(&reader).await.assert_ok();
    }

    // The owner still sees everything.
    app.get(format!("/repositories/{}/code/src/main.rs", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

/// The blob contents read through the viewer match the committed bytes.
#[laravel::test]
async fn the_viewer_content_matches_the_committed_blob(_app: Application) -> laravel::Result<()> {
    let (repository, _owner) = common::seed_code_repository().await?;

    let blob = support::blob_at_ref(repository.id, "main", "src/main.rs")
        .await?
        .expect("the blob exists");

    assert_eq!(blob.text.as_deref(), Some("fn main() {\n    println!(\"v2\");\n}\n"));
    assert!(!blob.binary);

    let image = support::blob_at_ref(repository.id, "main", "assets/logo.png")
        .await?
        .expect("the image exists");

    assert!(image.binary);
    assert!(image.text.is_none());

    let big = support::blob_at_ref(repository.id, "main", "big.txt")
        .await?
        .expect("big exists");
    assert!(big.too_large);
    assert_eq!(big.size, 1_500_000);

    // Raw bytes for the download.
    let raw = support::raw_blob_at_ref(repository.id, "main", "assets/logo.png")
        .await?
        .expect("raw exists");
    assert_eq!(raw[..4], [0x89, b'P', b'N', b'G']);

    // Missing paths come back None, not an error.
    assert!(support::blob_at_ref(repository.id, "main", "nope.txt").await?.is_none());
    assert!(
        support::raw_blob_at_ref(repository.id, "main", "nope.txt")
            .await?
            .is_none()
    );
    assert!(
        support::ref_path_kind(repository.id, "main", "nope.txt")
            .await?
            .is_none()
    );

    Ok(())
}
