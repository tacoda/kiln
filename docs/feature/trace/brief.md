# Product brief: trace

## Request

```text
GitHub issue tacoda/kiln#25: Trace code to its commit, change request, and agent session

## Outcome

From a file or line in the repository code browser, a reader can follow why it changed: the commit, the change request that landed it, the discussion, and any agent session that worked on it.

## Why now

This is kiln's distinctive promise — the forge holds the work's whole record. Today a landed commit links to nothing: after a change lands the branch is gone, and the repository has no code/commit view. The code browser (`#7`) and commit->CR mapping (`ChangeRequest.merge_commit_sha`, fast-forward land) unlock a unique "why" view that ordinary forges lack and Entire users value.

## Requirements

- **Commit trace**: from a commit (in the code browser/commit page/history), resolve the change request that landed it via `merge_commit_sha` (and/or branch build/landing records if needed); show linked CR summary, review/approval evidence, discussion link, and agent sessions that worked on it. If the commit is not from a landed CR (initial/imported/direct), show commit metadata and say so honestly.
- **File/line blame**: add a "Trace"/blame view in the code browser for a file using `git blame --porcelain` (or equivalent) against the selected ref; show per-line (or per-line-block) author, date, short sha, commit message; clicking opens the commit trace. Offer a concise blame list ("commits that touched this file") as fallback/performance path; cap huge files or compute lazily per file. Handle binary/empty files.
- **Performance & safety**: read-only git commands on the bare repo, path validated, operate on selected ref, timeouts; do not load whole history for large repos — blame one file and cap results.
- **UI**: accessible toggle in file viewer ("Trace lines"), line hover/selection keyboard usable, uses shared components, links work from blame to commit page and CR. In the case file, link commits to the trace.
- Tests: real git repo where a CR is landed via existing land action; commit maps to CR and agent session; blame maps lines across two commits; imported/unlinked commit handled; permission checks; large/binary file guard.

## Acceptance criteria

- [ ] Commit page shows linked change request/review/session when it came from a CR; honest otherwise.
- [ ] File blame/trace view works on a real repo and links lines to commits and CRs.
- [ ] Read-only, path-safe, tested with real git.
- [ ] Standard checks and E2E pass.

## Out of scope

Token-level semantic code navigation, cross-repository trails, blame across renames heuristics (basic follow is fine), AI summaries.

## Dependencies

Hard dependency on `#7` code browser/commit pages; useful with `#15` review links and `#21` agent links.
```

## Work

L

```text
A reader can follow any commit or file line to the change request, review evidence, and agent sessions behind it, on a real git repo, with honest fallback for unlinked commits
```

### Rework

None.

## Promises

### P2

Outcome

```text
A commit in the code browser resolves the change request that landed it: the commit page shows the linked CR summary, review/approval evidence, discussion link, and agent sessions, and says honestly when the commit is not from a landed CR
```

#### Amendment

None.

### P3

Outcome

```text
The file viewer has an accessible Trace-lines blame view: per-line author, date, short sha and commit message from git blame on the selected ref, each line linking to its commit trace, with a concise commits-that-touched-this-file fallback for binary or oversized files
```

#### Amendment

None.

### P4

Outcome

```text
Trace views are read-only, path-safe, timeout-bounded git operations behind RepositoryPolicy::view, verified against a real git repository including a landed change request, blame across two commits, and unlinked commits
```

#### Amendment

None.

### P5

Outcome

```text
P2
```

#### Amendment

None.

### P6

Outcome

```text
P3
```

#### Amendment

None.

### P7

Outcome

```text
P4
```

#### Amendment

None.

## Scope

None.

## Decisions

None.

## Journey

None.

## Slices

### S2

```text
From a commit page, a reader sees the change request that landed the commit — CR number, title, state, approvals, discussion link, and agent sessions — or an honest note that the commit is not from a landed change request
```

#### Promises

P5

#### Depends on

None.

#### Slice work

None.

### S3

```text
The file viewer has an accessible "Trace lines" toggle: on the selected ref it shows per-line blame (author, date, short sha, commit message) from git blame --porcelain, each line block linking to its commit trace; binary and oversized files get the concise commits-that-touched-this-file list instead
```

#### Promises

P6

#### Depends on

None.

#### Slice work

None.

### S4

```text
Trace routes are read-only, path-safe, timeout-bounded git operations behind RepositoryPolicy::view, proven on a real git repository
```

#### Promises

P7

#### Depends on

None.

#### Slice work

None.
