use laravel::process::Process;
use serde::Serialize;
use sha2::Digest;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use super::refused;

use crate::models::ChangeRequest;
use crate::support::{head_sha, repository_dir, worktree_dir};

/// One write lock per change request's worktree, so a version check and
/// the write it guards cannot interleave with another writer's.
static WORKTREE_WRITE_LOCKS: LazyLock<tokio::sync::Mutex<HashMap<u64, Arc<tokio::sync::Mutex<()>>>>> =
    LazyLock::new(|| tokio::sync::Mutex::new(HashMap::new()));

/// The write lock for one change request's worktree. Hold it across a
/// version check and the write that follows, so a concurrent writer cannot
/// slip between them.
pub async fn worktree_write_lock(change_request_id: u64) -> Arc<tokio::sync::Mutex<()>> {
    WORKTREE_WRITE_LOCKS
        .lock()
        .await
        .entry(change_request_id)
        .or_default()
        .clone()
}

/// Everything the browser editor needs, jailed to a change request's
/// worktree: paths never escape it, and writes stay inside it.
pub fn jail(worktree: &str, path: &str) -> laravel::Result<String> {
    laravel::abort_if(path.contains("..") || path.starts_with('/'), 400)?;

    let root = std::fs::canonicalize(worktree).unwrap_or_else(|_| std::path::PathBuf::from(worktree));

    let full = root.join(path);

    // An existing path resolves through symlinks; a file the worktree
    // doesn't have yet resolves against the worktree itself, which the
    // prefix check then trusts.
    let canonical = std::fs::canonicalize(&full).unwrap_or(full);

    laravel::abort_unless(canonical.starts_with(&root), 400)?;

    Ok(canonical.display().to_string())
}

/// One file in a worktree, as the browser's file tree needs it.
#[derive(Clone, serde::Serialize)]
pub struct WorktreeFile {
    pub path: String,
    pub size: u64,
    pub is_text: bool,
}

/// The worktree's files, skipping `.git`.
pub async fn files(change_request: &ChangeRequest) -> laravel::Result<Vec<WorktreeFile>> {
    let worktree = worktree_dir(change_request.id);

    let mut files = Vec::new();
    let mut stack = vec![worktree.clone()];

    while let Some(current) = stack.pop() {
        let mut reader = match tokio::fs::read_dir(&current).await {
            Ok(reader) => reader,
            Err(_) => continue,
        };

        while let Ok(Some(entry)) = reader.next_entry().await {
            if entry.file_name().to_string_lossy() == ".git" {
                continue;
            }

            if entry.file_type().await.is_ok_and(|kind| kind.is_dir()) {
                stack.push(entry.path().display().to_string());
                continue;
            }

            let relative = entry.path().display().to_string().replace(&format!("{worktree}/"), "");

            let size = entry.metadata().await.map(|meta| meta.len()).unwrap_or(0);

            files.push(WorktreeFile {
                path: relative,
                size,
                is_text: is_text(&entry.path()).await,
            });
        }
    }

    files.sort_by(|left, right| left.path.cmp(&right.path));

    Ok(files)
}

async fn is_text(path: &std::path::Path) -> bool {
    match tokio::fs::read(path).await {
        Ok(bytes) => !bytes[..bytes.len().min(8000)].contains(&0),
        Err(_) => false,
    }
}

/// One line on a diff: an added or deleted line, a hunk header, or context.
/// `number` is the line's place on the new side — the anchor a diff
/// comment attaches to; hunks and deletions have none.
#[derive(Serialize)]
pub struct DiffLine {
    pub kind: String,
    pub text: String,
    pub number: Option<u64>,
}

/// One file's part of a diff against the base branch.
#[derive(Serialize)]
pub struct DiffFile {
    pub path: String,
    pub lines: Vec<DiffLine>,
}

/// The change against the base branch, parsed from `git diff`. Untracked files
/// join through intent-to-add, so an uncommitted new file shows too; the
/// intent entry is what `git add -A` commits anyway.
pub async fn diff(change_request: &ChangeRequest) -> laravel::Result<Vec<DiffFile>> {
    let worktree = worktree_dir(change_request.id);

    Process::new(["git", "add", "-N", "."])
        .path(&worktree)
        .run()
        .await?
        .ensure_successful()?;

    // `--no-renames` keeps renames as delete+add (the parser's bread and
    // butter); `core.quotePath=false` keeps non-ASCII paths unquoted.
    let output = Process::new([
        "git",
        "-c",
        "core.quotePath=false",
        "diff",
        "--no-renames",
        "--no-ext-diff",
        &change_request.base_branch,
    ])
    .path(&worktree)
    .run()
    .await?
    .ensure_successful()?
    .output()
    .to_string();

    Ok(parse_diff(&output))
}

/// Extended diff headers carry no content. Content lines always start with
/// `+`, `-`, or a space, so these prefixes never match one.
const EXTENDED_HEADERS: [&str; 12] = [
    "index ",
    "old mode ",
    "new mode ",
    "deleted file ",
    "new file ",
    "copy from ",
    "copy to ",
    "rename from ",
    "rename to ",
    "similarity index ",
    "dissimilarity index ",
    "\\ No newline",
];

/// Parses `git diff` text into files and lines. Shared by the worktree diff,
/// the branch diff against a base ref, and a commit's diff against its parent.
/// Callers pass `--no-renames -c core.quotePath=false` so paths arrive raw;
/// C-quoted paths (control characters in a name) are still unquoted here.
pub fn parse_diff(output: &str) -> Vec<DiffFile> {
    let mut files = Vec::<DiffFile>::new();

    // The new side's line counter, restarted by every hunk header.
    let mut new_line: Option<u64> = None;
    // Whether the current file has seen a hunk: `---`/`+++` name the file
    // only in the header block, before the first `@@` (a deleted line whose
    // text starts with `-- ` would otherwise look like a header).
    let mut seen_hunk = false;

    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            files.push(DiffFile {
                path: diff_header_path(rest),
                lines: Vec::new(),
            });
            seen_hunk = false;
            continue;
        }

        let Some(file) = files.last_mut() else { continue };

        if !seen_hunk {
            if let Some(rest) = line.strip_prefix("+++ ") {
                if rest != "/dev/null" {
                    file.path = strip_diff_prefix(rest);
                }
                continue;
            }

            if let Some(rest) = line.strip_prefix("--- ") {
                if rest != "/dev/null" {
                    file.path = strip_diff_prefix(rest);
                }
                continue;
            }
        }

        if line.starts_with("@@") {
            // `@@ -oldStart[,oldCount] +newStart[,newCount] @@ section`:
            // the new side starts at the number in the second range.
            new_line = line
                .split_whitespace()
                .nth(2)
                .and_then(|range| range.strip_prefix('+'))
                .and_then(|range| range.split(',').next())
                .and_then(|start| start.parse().ok());

            seen_hunk = true;

            file.lines.push(DiffLine {
                kind: "hunk".to_owned(),
                text: line.to_owned(),
                number: None,
            });

            continue;
        }

        if line.starts_with("Binary files ") {
            file.lines.push(DiffLine {
                kind: "binary".to_owned(),
                text: line.to_owned(),
                number: None,
            });
            continue;
        }

        if EXTENDED_HEADERS.iter().any(|prefix| line.starts_with(prefix)) {
            continue;
        }

        let (kind, text) = if let Some(text) = line.strip_prefix('+') {
            ("add", text)
        } else if let Some(text) = line.strip_prefix('-') {
            ("del", text)
        } else {
            ("context", line.strip_prefix(' ').unwrap_or(line))
        };

        // Additions and context sit on the new side; deletions don't.
        let number = if kind == "del" { None } else { new_line };

        if kind != "del" {
            new_line = new_line.map(|n| n + 1);
        }

        file.lines.push(DiffLine {
            kind: kind.to_owned(),
            text: text.to_owned(),
            number,
        });
    }

    files
}

/// The path from a `diff --git a/<old> b/<new>` header line, used until the
/// `---`/`+++` lines name the file properly. Splits at the last ` b/` so a
/// space in the old path does not break it.
fn diff_header_path(rest: &str) -> String {
    // Git terminates a header path containing whitespace with a tab.
    let rest = rest.strip_suffix('\t').unwrap_or(rest);

    match rest.rfind(" b/") {
        Some(index) => unquote_diff_path(&rest[index + 3..]),
        None => unquote_diff_path(rest),
    }
}

/// Strips the `a/`/`b/` prefix a `---`/`+++` header line carries.
fn strip_diff_prefix(path: &str) -> String {
    // A quoted path carries the prefix inside the quotes; a path with
    // whitespace is tab-terminated outside them.
    let path = unquote_diff_path(path.strip_suffix('\t').unwrap_or(path));

    path.strip_prefix("a/")
        .or_else(|| path.strip_prefix("b/"))
        .unwrap_or(&path)
        .to_owned()
}

/// Unquotes git's C-style quoted path (`"caf\303\251.txt"` → `café.txt`).
fn unquote_diff_path(path: &str) -> String {
    let Some(inner) = path.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')) else {
        return path.to_owned();
    };

    let mut out: Vec<u8> = Vec::new();
    let mut rest = inner.as_bytes().iter();

    while let Some(&byte) = rest.next() {
        if byte != b'\\' {
            out.push(byte);
            continue;
        }

        match rest.next() {
            Some(b'n') => out.push(b'\n'),
            Some(b't') => out.push(b'\t'),
            Some(b'r') => out.push(b'\r'),
            Some(b'"') => out.push(b'"'),
            Some(b'\\') => out.push(b'\\'),
            Some(&digit @ b'0'..=b'7') => {
                let mut octal = vec![digit];
                for _ in 0..2 {
                    match rest.next() {
                        Some(&next @ b'0'..=b'7') => octal.push(next),
                        _ => break,
                    }
                }
                let text = std::str::from_utf8(&octal).unwrap_or("0");
                if let Ok(value) = u8::from_str_radix(text, 8) {
                    out.push(value);
                }
            }
            Some(&other) => {
                out.push(b'\\');
                out.push(other);
            }
            None => out.push(b'\\'),
        }
    }

    String::from_utf8_lossy(&out).into_owned()
}

/// Rebases the change branch onto the base branch as `name <email>` (the
/// signed-in person in the browser). On a conflict the rebase stays mid-flight:
/// the conflicted files sit in the worktree with their markers, and the Files
/// tab settles them — continue or abort there. Returns whether the rebase is
/// waiting for resolution.
pub async fn rebase(change_request: &ChangeRequest, name: &str, email: &str) -> laravel::Result<bool> {
    let worktree = worktree_dir(change_request.id);

    let result = Process::new([
        "git",
        "-c",
        &format!("user.name={}", sanitize_identity(name, "kiln")),
        "-c",
        &format!("user.email={}", sanitize_identity(email, "kiln@localhost")),
        "rebase",
        &change_request.base_branch,
    ])
    .path(&worktree)
    .run()
    .await?;

    if result.successful() {
        return Ok(false);
    }

    if conflicts(change_request).await?.is_empty() {
        // Not a conflict — say, a dirty worktree or a missing branch. Leave
        // the branch as it was.
        Process::new(["git", "rebase", "--abort"])
            .path(&worktree)
            .run()
            .await
            .ok();

        return Err(refused("the rebase failed — the branch is untouched").into());
    }

    Ok(true)
}

/// Whether a rebase is mid-flight in the worktree.
pub async fn rebasing(change_request: &ChangeRequest) -> laravel::Result<bool> {
    let worktree = worktree_dir(change_request.id);

    let output = Process::new([
        "git",
        "rev-parse",
        "--git-path",
        "rebase-merge",
        "--git-path",
        "rebase-apply",
    ])
    .path(&worktree)
    .run()
    .await?
    .ensure_successful()?
    .output()
    .to_string();

    Ok(output.lines().any(|line| git_dir_has(&worktree, line.trim())))
}

/// The conflicted paths: what git reports as unmerged.
pub async fn conflicts(change_request: &ChangeRequest) -> laravel::Result<Vec<String>> {
    let result = Process::new(["git", "diff", "--name-only", "--diff-filter=U"])
        .path(worktree_dir(change_request.id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(result
        .output()
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect())
}

/// Continues the mid-flight rebase as `name <email>`: stages the settled
/// files and asks git to apply them. Returns whether the rebase still runs —
/// the next commit of a multi-commit change can conflict in turn.
pub async fn continue_rebase(change_request: &ChangeRequest, name: &str, email: &str) -> laravel::Result<bool> {
    let worktree = worktree_dir(change_request.id);

    if !rebasing(change_request).await? {
        return Err(refused("no rebase is in progress").into());
    }

    // A conflict is settled when its file no longer carries markers — the
    // editor wrote the resolution, or the path is gone (deletion counts).
    // The unsettled ones are named so the person knows what to open.
    let unmerged = conflicts(change_request).await?;

    let mut unsettled = Vec::new();

    for path in &unmerged {
        if carries_markers(&worktree, path).await {
            unsettled.push(path.clone());
        }
    }

    if !unsettled.is_empty() {
        let named = unsettled.iter().map(|path| path.as_str()).collect::<Vec<_>>();

        return Err(refused(format!(
            "these files still carry conflicts — settle them in the files tab: {}",
            named.join(", ")
        ))
        .into());
    }

    for path in &unmerged {
        Process::new(["git", "add", "--", path])
            .path(&worktree)
            .run()
            .await?
            .ensure_successful()?;
    }

    // `core.editor=true` keeps the original commit message; nobody edits it
    // here.
    let result = Process::new([
        "git",
        "-c",
        &format!("user.name={}", sanitize_identity(name, "kiln")),
        "-c",
        &format!("user.email={}", sanitize_identity(email, "kiln@localhost")),
        "-c",
        "core.editor=true",
        "rebase",
        "--continue",
    ])
    .path(&worktree)
    .run()
    .await?;

    if !result.successful() {
        if rebasing(change_request).await? {
            // The next commit conflicts in turn; the worktree shows it.
            return Ok(true);
        }

        Process::new(["git", "rebase", "--abort"])
            .path(&worktree)
            .run()
            .await
            .ok();

        return Err(refused("the rebase could not continue — the branch is untouched").into());
    }

    Ok(false)
}

/// Whether a worktree file still opens with a conflict marker. A path that
/// no longer exists was settled by deletion.
async fn carries_markers(worktree: &str, path: &str) -> bool {
    let full = match jail(worktree, path) {
        Ok(full) => full,
        Err(_) => return false,
    };

    match tokio::fs::read_to_string(&full).await {
        Ok(contents) => contents.lines().any(|line| line.starts_with("<<<<<<< ")),
        Err(_) => false,
    }
}

/// Aborts the mid-flight rebase: the branch returns to its previous tip.
pub async fn abort_rebase(change_request: &ChangeRequest) -> laravel::Result<()> {
    if !rebasing(change_request).await? {
        return Err(refused("no rebase is in progress").into());
    }

    Process::new(["git", "rebase", "--abort"])
        .path(worktree_dir(change_request.id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

/// A conflicted path, checked the way git addresses it: relative to the
/// repository root, no traversal, no control characters. A bad path is a
/// client error (400), not a conflict-state refusal (409).
pub fn validate_conflict_path(path: &str) -> laravel::Result<()> {
    if let Err(error) = super::git::validate_tree_path(path) {
        laravel::abort!(400, "{}", error.message);
    }

    Ok(())
}

/// One side of a conflicted path, read from the unmerged index: stage 1 is
/// the base, 2 ours (the base branch mid-rebase), 3 theirs (the change
/// being replayed). `None` when the stage is absent — an add/add conflict
/// has no base, a delete leaves only one side.
pub async fn conflict_side(change_request: &ChangeRequest, stage: u8, path: &str) -> laravel::Result<Option<Vec<u8>>> {
    validate_conflict_path(path)?;

    let spec = format!(":{stage}:{path}");

    let result = Process::new(["git", "show", &spec])
        .path(worktree_dir(change_request.id))
        .run()
        .await?;

    if result.successful() {
        Ok(Some(result.output_bytes().to_vec()))
    } else {
        Ok(None)
    }
}

/// Git's binary sniff: a NUL in the first 8000 bytes marks the blob binary.
fn bytes_are_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(8000).any(|byte| *byte == 0)
}

/// One conflicted file as the resolution UI needs it: the three sides
/// (absent sides are `None`), whether the file is binary, and the
/// conflict hunks parsed from the worktree's marker file.
#[derive(Clone, Serialize)]
pub struct ConflictDetail {
    pub path: String,
    pub binary: bool,
    pub base: Option<String>,
    pub ours: Option<String>,
    pub theirs: Option<String>,
    pub hunks: Vec<ConflictHunk>,
}

/// One conflict hunk: the ours and theirs sections (and the base section
/// when the merge style carries one).
#[derive(Clone, Serialize)]
pub struct ConflictHunk {
    pub ours: String,
    pub theirs: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
}

/// Reads the resolution surface for one conflicted path: index stages for
/// the whole-file sides, the worktree file for the parsed hunks.
pub async fn conflict_detail(change_request: &ChangeRequest, path: &str) -> laravel::Result<ConflictDetail> {
    validate_conflict_path(path)?;

    let base = conflict_side(change_request, 1, path).await?;
    let ours = conflict_side(change_request, 2, path).await?;
    let theirs = conflict_side(change_request, 3, path).await?;

    let binary = [&base, &ours, &theirs]
        .into_iter()
        .flatten()
        .any(|bytes| bytes_are_binary(bytes));

    let to_text = |bytes: &Option<Vec<u8>>| bytes.as_ref().map(|b| String::from_utf8_lossy(b).into_owned());

    let (base, ours, theirs) = if binary {
        (None, None, None)
    } else {
        (to_text(&base), to_text(&ours), to_text(&theirs))
    };

    let hunks = match read(change_request, path).await {
        Ok(contents) if !binary => parse_conflict_hunks(&contents),
        _ => Vec::new(),
    };

    Ok(ConflictDetail {
        path: path.to_owned(),
        binary,
        base,
        ours,
        theirs,
        hunks,
    })
}

/// One parsed piece of a marker-laden file: plain text between hunks, or
/// one conflict hunk.
enum Segment {
    Plain(String),
    Hunk(ConflictHunk),
}

/// Splits a marker-laden file into plain and hunk segments. Markers are
/// git's defaults: `<<<<<<< `, optional diff3 `||||||| `, `=======`,
/// `>>>>>>> `.
fn parse_segments(contents: &str) -> Vec<Segment> {
    #[derive(PartialEq)]
    enum Side {
        Plain,
        Base,
        Ours,
        Theirs,
    }

    let mut segments: Vec<Segment> = Vec::new();
    let mut plain = String::new();
    let mut side = Side::Plain;
    let mut ours = String::new();
    let mut theirs = String::new();
    let mut base = String::new();
    let mut in_hunk = false;

    let flush_plain = |plain: &mut String, segments: &mut Vec<Segment>| {
        if !plain.is_empty() {
            segments.push(Segment::Plain(std::mem::take(plain)));
        }
    };

    let flush_hunk =
        |in_hunk: &mut bool, ours: &mut String, theirs: &mut String, base: &mut String, segments: &mut Vec<Segment>| {
            if *in_hunk {
                let base = if base.is_empty() {
                    None
                } else {
                    Some(std::mem::take(base))
                };
                segments.push(Segment::Hunk(ConflictHunk {
                    ours: std::mem::take(ours),
                    theirs: std::mem::take(theirs),
                    base,
                }));
                *in_hunk = false;
            }
        };

    // split_inclusive keeps each line's own terminator, so a rebuilt
    // resolution preserves the file byte for byte, trailing newline
    // included.
    for line in contents.split_inclusive('\n') {
        let body = line
            .strip_suffix('\n')
            .map(|without_lf| without_lf.strip_suffix('\r').unwrap_or(without_lf))
            .unwrap_or(line);

        if body.starts_with("<<<<<<< ") {
            flush_plain(&mut plain, &mut segments);
            flush_hunk(&mut in_hunk, &mut ours, &mut theirs, &mut base, &mut segments);
            in_hunk = true;
            side = Side::Ours;
        } else if body.starts_with(">>>>>>> ") {
            flush_hunk(&mut in_hunk, &mut ours, &mut theirs, &mut base, &mut segments);
            side = Side::Plain;
        } else if in_hunk && body.starts_with("||||||| ") {
            side = Side::Base;
        } else if in_hunk && body == "=======" {
            side = Side::Theirs;
        } else {
            match side {
                Side::Plain => plain.push_str(line),
                Side::Ours => ours.push_str(line),
                Side::Theirs => theirs.push_str(line),
                Side::Base => base.push_str(line),
            }
        }
    }

    flush_plain(&mut plain, &mut segments);
    flush_hunk(&mut in_hunk, &mut ours, &mut theirs, &mut base, &mut segments);

    segments
}

/// Parses a marker-laden file into its conflict hunks.
pub fn parse_conflict_hunks(contents: &str) -> Vec<ConflictHunk> {
    parse_segments(contents)
        .into_iter()
        .filter_map(|segment| match segment {
            Segment::Hunk(hunk) => Some(hunk),
            Segment::Plain(_) => None,
        })
        .collect()
}

/// Rebuilds a conflicted file's content for one whole-file resolution:
/// plain text is kept, each hunk contributes its chosen side ("both" takes
/// ours then theirs). `None` when the file carries no parsable hunks.
pub fn resolved_content(contents: &str, resolution: &str) -> Option<String> {
    let segments = parse_segments(contents);

    if !segments.iter().any(|segment| matches!(segment, Segment::Hunk(_))) {
        return None;
    }

    let mut out = String::new();

    for segment in segments {
        match segment {
            Segment::Plain(text) => out.push_str(&text),
            Segment::Hunk(hunk) => {
                if resolution == "ours" || resolution == "both" {
                    out.push_str(&hunk.ours);
                }
                if resolution == "theirs" || resolution == "both" {
                    out.push_str(&hunk.theirs);
                }
            }
        }
    }

    Some(out)
}

/// The resolution choices a conflicted file accepts.
pub const RESOLUTIONS: [&str; 4] = ["ours", "theirs", "both", "edit"];

/// Settles one conflicted path and stages it, so the rebase's continue can
/// apply it. Text resolutions rebuild the file from its hunks (falling back
/// to the index side when the markers are gone); an edit takes the given
/// content and is refused while it still carries markers; a binary file
/// takes exactly one side. Returns the paths still conflicted.
pub async fn resolve_conflict(
    change_request: &ChangeRequest,
    path: &str,
    resolution: &str,
    content: Option<&str>,
) -> laravel::Result<Vec<String>> {
    if !RESOLUTIONS.contains(&resolution) {
        return Err(refused(format!(
            "unknown resolution '{resolution}' — ours, theirs, both, or edit"
        ))
        .into());
    }

    if !rebasing(change_request).await? {
        return Err(refused("no rebase is in progress").into());
    }

    // The path is checked before anything is read or staged, so a traversal
    // attempt is a 400, never a 409 about conflict state.
    validate_conflict_path(path)?;

    let unmerged = conflicts(change_request).await?;

    if !unmerged.iter().any(|p| p == path) {
        return Err(refused(format!("'{path}' is not a conflicted path right now")).into());
    }

    let worktree = worktree_dir(change_request.id);
    let detail = conflict_detail(change_request, path).await?;

    let resolved: Vec<u8> = if detail.binary {
        if resolution != "ours" && resolution != "theirs" {
            return Err(refused("a binary conflict takes exactly one side — ours or theirs").into());
        }

        let stage = if resolution == "ours" { 2 } else { 3 };

        conflict_side(change_request, stage, path)
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("the {resolution} side of '{path}' is missing")))?
    } else {
        match resolution {
            "ours" | "theirs" | "both" => {
                let working = read(change_request, path).await?;

                match resolved_content(&working, resolution) {
                    Some(text) => text.into_bytes(),
                    None => {
                        // The markers are already gone; the index side is the answer.
                        let stage = if resolution == "theirs" { 3 } else { 2 };
                        conflict_side(change_request, stage, path).await?.ok_or_else(|| {
                            laravel::Error::msg(format!("the {resolution} side of '{path}' is missing"))
                        })?
                    }
                }
            }
            _ => {
                let content = content.ok_or_else(|| laravel::Error::msg("an edit resolution needs its content"))?;

                if content.lines().any(|line| line.starts_with("<<<<<<< ")) {
                    return Err(refused(format!(
                        "'{path}' still carries conflict markers — resolve every hunk before staging"
                    ))
                    .into());
                }

                content.as_bytes().to_vec()
            }
        }
    };

    let _write_guard = worktree_write_lock(change_request.id).await;

    let full = jail(&worktree, path)?;

    if let Some(parent) = std::path::Path::new(&full).parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::write(&full, &resolved).await?;

    Process::new(["git", "add", "--", path])
        .path(&worktree)
        .run()
        .await?
        .ensure_successful()?;

    conflicts(change_request).await
}

/// Resolves a `--git-path` answer against the worktree and reports whether
/// the file exists — an in-flight rebase leaves its marker files behind.
fn git_dir_has(worktree: &str, line: &str) -> bool {
    if line.is_empty() {
        return false;
    }

    let path = std::path::Path::new(line);

    if path.is_absolute() {
        path.exists()
    } else {
        std::path::Path::new(worktree).join(path).exists()
    }
}

/// Reads one text file from the worktree.
pub async fn read(change_request: &ChangeRequest, path: &str) -> laravel::Result<String> {
    let full = jail(&worktree_dir(change_request.id), path)?;

    match tokio::fs::read_to_string(&full).await {
        Ok(contents) => Ok(contents),
        Err(error) => laravel::abort!(409, "couldn't read {path}: {error} — is it a text file?"),
    }
}

/// Writes one text file into the worktree, creating parent directories.
pub async fn write(change_request: &ChangeRequest, path: &str, content: &str) -> laravel::Result<()> {
    let full = jail(&worktree_dir(change_request.id), path)?;

    if let Some(parent) = std::path::Path::new(&full).parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::write(&full, content).await?;

    Ok(())
}

/// The content version of one worktree file: a hash of its current bytes.
/// `None` when the file is absent, so a file that vanished outside the editor
/// is a conflict too.
pub async fn version_of(change_request: &ChangeRequest, path: &str) -> laravel::Result<Option<String>> {
    let full = jail(&worktree_dir(change_request.id), path)?;

    match tokio::fs::read(&full).await {
        Ok(bytes) => Ok(Some(hex::encode(sha2::Sha256::digest(&bytes)))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(laravel::Error::msg(format!("couldn't read {path}: {error}"))),
    }
}

/// Records who last wrote a worktree file and at which content version.
/// Saves, renames, deletes, and commits all land here; the row is keyed by
/// (change request, path), so the latest writer replaces the earlier one.
pub async fn record_file_writer(
    change_request: &ChangeRequest,
    path: &str,
    writer_name: &str,
    user_id: Option<u64>,
    version: Option<String>,
) -> laravel::Result<()> {
    use crate::models::WorktreeFileEdit;

    let existing = WorktreeFileEdit::query()
        .filter(WorktreeFileEdit::change_request_id.eq(change_request.id))
        .filter(WorktreeFileEdit::path.eq(path))
        .first()
        .await?;

    match existing {
        Some(mut row) => {
            laravel::model::update!(row {
                writer_name: writer_name.to_owned(),
                user_id,
                version,
            })
            .await?;
        }
        None => {
            laravel::model::create!(WorktreeFileEdit {
                change_request_id: change_request.id,
                path: path.to_owned(),
                writer_name: writer_name.to_owned(),
                user_id,
                version,
            })
            .await?;
        }
    }

    Ok(())
}

/// Drops the last-writer row of a path, for renames and deletes.
pub async fn forget_file_writer(change_request: &ChangeRequest, path: &str) -> laravel::Result<()> {
    use crate::models::WorktreeFileEdit;

    WorktreeFileEdit::query()
        .filter(WorktreeFileEdit::change_request_id.eq(change_request.id))
        .filter(WorktreeFileEdit::path.eq(path))
        .delete()
        .await?;

    Ok(())
}

/// The path a `git status --porcelain` line names, following a rename to its
/// new path and stripping git's quoting. The line may already be trimmed, so
/// the two status columns are dropped, not a fixed width.
fn status_path(line: &str) -> &str {
    let rest = line.get(2..).unwrap_or(line).trim_start();

    let path = match rest.split_once(" -> ") {
        Some((_, new)) => new,
        None => rest,
    };

    path.strip_prefix('"')
        .and_then(|stripped| stripped.strip_suffix('"'))
        .unwrap_or(path)
}

/// Deletes one file from the worktree. Directories are refused: the browser
/// tree lists files, and a recursive delete is too easy to misdirect.
pub async fn delete(change_request: &ChangeRequest, path: &str) -> laravel::Result<()> {
    let full = jail(&worktree_dir(change_request.id), path)?;

    let metadata = tokio::fs::metadata(&full)
        .await
        .map_err(|error| laravel::Error::msg(format!("couldn't find {path}: {error}")))?;

    if metadata.is_dir() {
        return Err(refused(format!("{path} is a directory — delete its files one by one")).into());
    }

    tokio::fs::remove_file(&full).await?;

    Ok(())
}

/// Renames one file in the worktree. The target must not exist, and the
/// source must be a file.
pub async fn rename(change_request: &ChangeRequest, path: &str, new_path: &str) -> laravel::Result<()> {
    let worktree = worktree_dir(change_request.id);

    let from = jail(&worktree, path)?;
    let to = jail(&worktree, new_path)?;

    let metadata = tokio::fs::metadata(&from)
        .await
        .map_err(|error| laravel::Error::msg(format!("couldn't find {path}: {error}")))?;

    if metadata.is_dir() {
        return Err(refused(format!("{path} is a directory — rename its files one by one")).into());
    }

    if tokio::fs::metadata(&to).await.is_ok() {
        return Err(refused(format!("{new_path} already exists")).into());
    }

    if let Some(parent) = std::path::Path::new(&to).parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::rename(&from, &to).await?;

    Ok(())
}

/// The worktree's git status, one `XY path` line per changed file.
/// Untracked files expand individually rather than collapsing to their
/// directory, so consumers match real paths.
pub async fn status(change_request: &ChangeRequest) -> laravel::Result<Vec<String>> {
    let result = Process::new(["git", "status", "--porcelain", "-uall"])
        .path(worktree_dir(change_request.id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(result
        .output()
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect())
}

/// Git `-c user.name=...` values must be single-line and non-empty; a person
/// whose name cleans up to nothing still gets a valid identity.
fn sanitize_identity(value: &str, fallback: &str) -> String {
    let cleaned: String = value
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_owned();

    if cleaned.is_empty() {
        fallback.to_owned()
    } else {
        cleaned
    }
}

/// Commits everything in the worktree as `name <email>` and returns the new
/// tip. The caller fires checks on it. Browser commits pass the signed-in
/// user; agent-filed work passes the agent identity. Each committed file's
/// last-writer row is recorded with the committer's name. Refused while a
/// rebase is mid-flight: the commit would trample the rebase's state.
pub async fn commit_as(
    change_request: &ChangeRequest,
    message: &str,
    name: &str,
    email: &str,
) -> laravel::Result<String> {
    let worktree = worktree_dir(change_request.id);

    if rebasing(change_request).await? {
        return Err(refused("a rebase is in progress — settle its conflicts, then continue it").into());
    }

    let changed = status(change_request).await?;

    if changed.is_empty() {
        return Err(refused("the worktree has nothing to commit yet").into());
    }

    Process::new(["git", "add", "-A"])
        .path(&worktree)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-c",
        &format!("user.name={}", sanitize_identity(name, "kiln")),
        "-c",
        &format!("user.email={}", sanitize_identity(email, "kiln@localhost")),
        "commit",
        "-m",
        message,
    ])
    .path(&worktree)
    .run()
    .await?
    .ensure_successful()?;

    let tip = Process::new(["git", "rev-parse", "HEAD"])
        .path(&worktree)
        .run()
        .await?
        .ensure_successful()?
        .output()
        .trim()
        .to_owned();

    // The commit is the last writer of every file it touched; agent commits
    // carry the agent identity in the name alone.
    for line in &changed {
        let path = status_path(line);

        let version = version_of(change_request, path).await?;

        record_file_writer(change_request, path, name, None, version).await?;
    }

    Ok(tip)
}

/// The paths a worktree's git status currently reports as changed.
pub async fn changed_paths(change_request: &ChangeRequest) -> laravel::Result<Vec<String>> {
    Ok(status(change_request)
        .await?
        .iter()
        .map(|line| status_path(line).to_owned())
        .collect())
}

/// Records a configuration change's check: the workflow file parses. This is
/// the evidence a workflow-creation change request lands on, even when the new
/// workflow does not itself trigger on `change_request`.
pub async fn fire_config_check(change_request: &ChangeRequest, path: &str) -> laravel::Result<u64> {
    let repository = change_request.repository().first_or_fail().await?;

    let Some(tip) = head_sha(repository.id, &change_request.head_branch).await? else {
        return Err(refused("the change branch is gone; close this change request").into());
    };

    let build = laravel::model::create!(crate::models::Build {
        repository: &repository,
        branch: change_request.head_branch.clone(),
        sha: tip,
        status: crate::models::BuildStatus::Succeeded,
        trigger: "change_request".to_owned(),
        workflow_path: None,
        workflow_name: None,
        inputs: None,
        started_at: Some(laravel::now()),
        finished_at: Some(laravel::now()),
    })
    .await?;

    laravel::model::create!(crate::models::BuildStep {
        build: &build,
        name: format!("validate {path}"),
        status: crate::models::StepStatus::Succeeded,
        output: Some("the workflow file parses".to_owned()),
        started_at: Some(laravel::now()),
        finished_at: Some(laravel::now()),
    })
    .await?;

    Ok(build.id)
}

/// Fires one run per matching workflow on the change branch at its current
/// tip. Returns the first run so the browser has somewhere to land.
pub async fn fire_checks(change_request: &ChangeRequest) -> laravel::Result<u64> {
    let repository = change_request.repository().first_or_fail().await?;

    let tip = Process::new(["git", "rev-parse", &change_request.head_branch])
        .path(repository_dir(change_request.repository_id))
        .run()
        .await?
        .ensure_successful()?
        .output()
        .trim()
        .to_owned();

    let runs = crate::jobs::start_runs(
        repository.id,
        &change_request.head_branch,
        &tip,
        "change_request",
        None,
        None,
        false,
    )
    .await?;

    runs.into_iter()
        .next()
        .ok_or_else(|| refused("this change declares no checks — add a workflow or build commands").into())
}

/// Whether the change request's worktree is present on disk.
pub async fn exists(change_request: &ChangeRequest) -> bool {
    tokio::fs::metadata(worktree_dir(change_request.id))
        .await
        .is_ok_and(|metadata| metadata.is_dir())
}

/// The worktree's directory for a change request — re-exported for the
/// handler's binary-file downloads.
pub fn dir(change_request: &ChangeRequest) -> String {
    worktree_dir(change_request.id)
}
