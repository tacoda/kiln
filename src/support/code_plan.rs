use std::collections::{BTreeMap, BTreeSet};

use laravel::process::Process;
use serde::Serialize;

use crate::models::ChangeRequest;
use crate::support::{read_worktree_file, worktree_dir, worktree_files, worktree_status};

/// One room on the plan: a module file with the directory it lives in.
#[derive(Serialize)]
pub struct PlanModule {
    pub path: String,
    pub room: String,
    pub is_text: bool,
    pub size: u64,
}

/// The code as the reviewer walks it: rooms, the routes between them,
/// what this change touches, and the paths a request takes to reach it.
#[derive(Serialize)]
pub struct CodePlan {
    pub modules: Vec<PlanModule>,
    pub edges: Vec<(String, String)>,
    pub changed: Vec<String>,
    pub paths: Vec<Vec<String>>,
}

/// Builds the floor plan from the worktree: every file is a module, and
/// Rust sources wire the routes between them through `mod` declarations
/// and `use crate::` paths.
pub async fn code_plan(change_request: &ChangeRequest) -> laravel::Result<CodePlan> {
    let files = worktree_files(change_request).await?;

    let mut modules = Vec::new();
    let mut sources: Vec<(String, String)> = Vec::new();

    for file in files {
        if file.path.ends_with(".rs") && file.is_text && file.size < 200_000 {
            sources.push((file.path.clone(), read_worktree_file(change_request, &file.path).await?));
        }

        modules.push(PlanModule {
            room: room_of(&file.path),
            path: file.path,
            is_text: file.is_text,
            size: file.size,
        });
    }

    let existing: BTreeSet<String> = modules.iter().map(|module| module.path.clone()).collect();
    let mut edges: BTreeSet<(String, String)> = BTreeSet::new();

    for (path, contents) in &sources {
        let dir = child_dir_of(path);

        for line in contents.lines() {
            if let Some(name) = mod_name(line) {
                for target in [format!("{dir}/{name}.rs"), format!("{dir}/{name}/mod.rs")] {
                    if existing.contains(&target) {
                        edges.insert((path.clone(), target));
                        break;
                    }
                }
            }

            let target = use_crate_path(line).and_then(|crate_path| resolve_crate_path(&crate_path, &existing));

            if let Some(target) = target.filter(|target| target != path) {
                edges.insert((path.clone(), target));
            }
        }
    }

    let edges: Vec<(String, String)> = edges.into_iter().collect();
    let changed = changed_files(change_request).await?;
    let paths = execution_paths(&changed, &edges);

    Ok(CodePlan {
        modules,
        edges,
        changed,
        paths,
    })
}

/// The walkable paths this change takes: for each module the change
/// touches, the shortest chain of `use`/`mod` routes from an entry module —
/// one nothing calls — down to it. A chain of one file is not a route, so
/// an isolated change lights up without one.
fn execution_paths(changed: &[String], edges: &[(String, String)]) -> Vec<Vec<String>> {
    let mut callers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut called: BTreeSet<&str> = BTreeSet::new();

    for (from, to) in edges {
        callers.entry(to).or_default().insert(from);
        called.insert(from);
    }

    let mut paths = Vec::new();

    for module in changed {
        // The chain grows one caller out at a time until it reaches a
        // module with no callers; a depth bound keeps a cycle honest.
        let mut level = vec![vec![module.as_str()]];
        let mut path: Option<Vec<&str>> = None;

        for _ in 0..8 {
            let mut next = Vec::new();

            for chain in &level {
                for up in callers.get(chain[0]).into_iter().flatten() {
                    if chain.contains(up) {
                        continue;
                    }

                    let mut candidate = vec![*up];
                    candidate.extend(chain.iter().copied());

                    if callers.contains_key(up) {
                        next.push(candidate);
                    } else if path.as_ref().is_none_or(|found| found.len() > candidate.len()) {
                        path = Some(candidate);
                    }
                }
            }

            level = next;

            if level.is_empty() {
                break;
            }
        }

        if let Some(path) = path.filter(|path| path.len() > 1) {
            paths.push(path.into_iter().map(str::to_owned).collect());
        }
    }

    paths
}

/// What this change touches: everything different from the base branch, plus
/// whatever the worktree holds uncommitted.
async fn changed_files(change_request: &ChangeRequest) -> laravel::Result<Vec<String>> {
    let worktree = worktree_dir(change_request.id);
    let mut changed = BTreeSet::new();

    let diff = Process::new(["git", "diff", "--name-only", &change_request.base_branch])
        .path(&worktree)
        .run()
        .await;

    if let Some(result) = diff.ok().filter(|result| result.successful()) {
        for line in result.output().lines() {
            changed.insert(line.trim().to_owned());
        }
    }

    for line in worktree_status(change_request).await? {
        // Status lines come trimmed, so the path starts after the first
        // space; renames keep their destination side.
        let path = line
            .split_once(' ')
            .map(|(_, rest)| rest.trim())
            .unwrap_or(line.as_str());
        let path = path.rsplit(" -> ").next().unwrap_or(path);
        if !path.is_empty() {
            changed.insert(path.to_owned());
        }
    }

    Ok(changed.into_iter().collect())
}

fn room_of(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();

    match parts.as_slice() {
        ["src", _] | [_] => "crate root".to_owned(),
        ["src", room, ..] | [room, ..] => (*room).to_owned(),
        [] => "crate root".to_owned(),
    }
}

/// Where `mod foo;` declared in this file looks for its child on disk.
fn child_dir_of(path: &str) -> String {
    let stem = path.strip_suffix(".rs").unwrap_or(path);

    match stem.rsplit_once('/') {
        Some((dir, "mod")) => dir.to_owned(),
        Some(("src", "main" | "lib")) => "src".to_owned(),
        _ => stem.to_owned(),
    }
}

fn mod_name(line: &str) -> Option<String> {
    let line = line.trim().strip_prefix("pub ").unwrap_or(line.trim());
    let rest = line.strip_prefix("mod ")?;
    let name = rest.strip_suffix(';')?.trim();

    (!name.is_empty()
        && !name.contains(' ')
        && !name.contains('{')
        && name.chars().all(|c| c.is_alphanumeric() || c == '_'))
    .then(|| name.to_owned())
}

fn use_crate_path(line: &str) -> Option<String> {
    let line = line.trim();
    let line = line.strip_prefix("pub ").unwrap_or(line);
    let rest = line.strip_prefix("use crate::")?;
    let end = rest
        .find(|c: char| c == ';' || c == '{' || c.is_whitespace())
        .unwrap_or(rest.len());
    let path = rest[..end].trim_end_matches("::");

    (!path.is_empty()).then(|| path.to_owned())
}

/// The most specific module file a `crate::a::b::c` path can name.
fn resolve_crate_path(crate_path: &str, existing: &BTreeSet<String>) -> Option<String> {
    let segments: Vec<&str> = crate_path.split("::").collect();

    for take in (1..=segments.len()).rev() {
        let joined = segments[..take].join("/");

        for candidate in [format!("src/{joined}.rs"), format!("src/{joined}/mod.rs")] {
            if existing.contains(&candidate) {
                return Some(candidate);
            }
        }
    }

    None
}
