use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::ChangeRequest;
use app::support;

mod common;

#[laravel::test]
async fn the_diff_shows_what_the_change_touches(app: Application) -> laravel::Result<()> {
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
        .form([("title", "A diffed change")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // Nothing changed yet: the diff is empty, not an error.
    app.get(format!("/change-requests/{}/diff", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#""files":"#);

    // The author saves a file in the worktree — uncommitted changes show too.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&author)
        .form([("path", "docs/notes.md"), ("content", "the kiln runs\n")])
        .await
        .assert_redirect();

    app.get(format!("/change-requests/{}/diff", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("docs\\/notes.md")
        .assert_see(r#""kind":"add","text":"the kiln runs""#);

    Ok(())
}

#[laravel::test]
async fn parse_diff_handles_quoted_paths_spaces_renames_binary_and_hunks(_app: Application) -> laravel::Result<()> {
    // A path with non-ASCII characters arrives C-quoted by default; the
    // parser unquotes it.
    let quoted = "diff --git \"a/caf\\303\\251.md\" \"b/caf\\303\\251.md\"\nindex 1111111..2222222 100644\n--- \"a/caf\\303\\251.md\"\n+++ \"b/caf\\303\\251.md\"\n@@ -1 +1 @@\n-old\n+new\n";
    let files = support::parse_diff(quoted);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "caf\u{e9}.md");
    assert_eq!(files[0].lines[1].kind, "del");
    assert_eq!(files[0].lines[2].kind, "add");
    assert_eq!(files[0].lines[2].number, Some(1));

    // A path with spaces: the ---/+++ lines name the file, not the header.
    let spaces = "diff --git a/my file.txt b/my file.txt\nindex 1111111..2222222 100644\n--- a/my file.txt\n+++ b/my file.txt\n@@ -1 +1 @@\n-old\n+new\n";
    let files = support::parse_diff(spaces);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "my file.txt");

    // A rename emitted without --no-renames still lands on the new path and
    // its rename headers are not content lines.
    let rename = "diff --git a/old.txt b/new.txt\nsimilarity index 90%\nrename from old.txt\nrename to new.txt\nindex 1111111..2222222 100644\n--- a/old.txt\n+++ b/new.txt\n@@ -1 +1 @@\n-old\n+new\n";
    let files = support::parse_diff(rename);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "new.txt");
    assert!(
        files[0]
            .lines
            .iter()
            .all(|line| line.kind != "context" || !line.text.starts_with("rename"))
    );

    // A binary file gets a binary marker, not garbage content.
    let binary = "diff --git a/logo.png b/logo.png\nindex 1111111..2222222 100644\nBinary files a/logo.png and b/logo.png differ\n";
    let files = support::parse_diff(binary);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "logo.png");
    assert_eq!(files[0].lines.len(), 1);
    assert_eq!(files[0].lines[0].kind, "binary");

    // Hunk headers restart the new-side line numbers, and a deleted line
    // that starts with `-- ` is content, not a file header.
    let hunks = "diff --git a/x.txt b/x.txt\nindex 1111111..2222222 100644\n--- a/x.txt\n+++ b/x.txt\n@@ -1,2 +1,2 @@\n keep\n--- not a header\n+added\n@@ -10,2 +10,3 @@ section + with plus\n ctx\n+more\n";
    let files = support::parse_diff(hunks);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "x.txt");

    let kinds: Vec<&str> = files[0].lines.iter().map(|line| line.kind.as_str()).collect();
    assert_eq!(kinds, ["hunk", "context", "del", "add", "hunk", "context", "add"]);

    let numbers: Vec<Option<u64>> = files[0].lines.iter().map(|line| line.number).collect();
    assert_eq!(numbers, [None, Some(1), None, Some(2), None, Some(10), Some(11)]);

    // Deleted and added files get their paths from the surviving side.
    let deleted = "diff --git a/gone.txt b/gone.txt\ndeleted file mode 100644\nindex 1111111..0000000\n--- a/gone.txt\n+++ /dev/null\n@@ -1 +0,0 @@\n-bye\n";
    let files = support::parse_diff(deleted);
    assert_eq!(files[0].path, "gone.txt");
    assert_eq!(files[0].lines[1].kind, "del");

    let added = "diff --git a/new.txt b/new.txt\nnew file mode 100644\nindex 0000000..1111111\n--- /dev/null\n+++ b/new.txt\n@@ -0,0 +1 @@\n+hello\n";
    let files = support::parse_diff(added);
    assert_eq!(files[0].path, "new.txt");
    assert_eq!(files[0].lines[1].kind, "add");
    assert_eq!(files[0].lines[1].number, Some(1));

    Ok(())
}

/// The branch diff parses a rename as delete+add with correct paths, and
/// the commit diff of a merge commit works against its first parent.
#[laravel::test]
async fn branch_and_commit_diffs_survive_renames_and_merges(_app: Application) -> laravel::Result<()> {
    let (repository, _owner) = common::seed_code_repository().await?;

    // feature/rename renames "my file.txt" to "renamed file.txt"; with
    // --no-renames the diff shows the deletion and the addition.
    let diff = support::branch_diff(repository.id, "main", "feature/rename").await?;

    let paths: Vec<&str> = diff.iter().map(|file| file.path.as_str()).collect();
    assert!(
        paths.contains(&"my file.txt"),
        "the old path shows as deleted: {paths:?}"
    );
    assert!(
        paths.contains(&"renamed file.txt"),
        "the new path shows as added: {paths:?}"
    );

    let merge = support::list_commits(repository.id, "main", 10).await?[0].sha.clone();
    let merge_diff = support::commit_diff(repository.id, &merge).await?;
    assert_eq!(merge_diff.len(), 1);
    assert_eq!(merge_diff[0].path, "SIDE.md");

    // The root commit diffs against the empty tree.
    let root = support::list_commits(repository.id, "main", 100)
        .await?
        .pop()
        .unwrap()
        .sha;
    let root_diff = support::commit_diff(repository.id, &root).await?;
    assert_eq!(root_diff.len(), 8);
    // The binary file is a marker, not content.
    let logo = root_diff.iter().find(|file| file.path == "assets/logo.png").unwrap();
    assert_eq!(logo.lines.len(), 1);
    assert_eq!(logo.lines[0].kind, "binary");

    Ok(())
}
