# Product brief: guided\-conflict\-resolution

## Request

```text
GitHub issue tacoda/kiln#24 — Guided conflict resolution for rebases: when a rebase is mid-flight, the change request and Files view show a clear conflict state: conflicted paths from git status, a per-file resolution surface showing base/ours/theirs (or parsed conflict-marker hunks) with actions accept ours / accept theirs / accept both / free edit; multi-hunk files handled; binary conflicts offer choose-one-side. Resolving a file stages it and returns to the conflict list with the remaining count visible. Continue rebase is disabled until all files are resolved and no conflict markers remain (server refuses with a message otherwise); Abort rebase stays available and restores state. Server endpoints for conflict state, file sides, and per-file resolve verify rebase state and path safety and use arg arrays, not shell interpolation; continue keeps current behaviour (fires checks after the rebase completes, records history). The raw text editor stays accessible as an advanced fallback. Real-git conflict tests cover: single file multi-hunk, add/add, resolve ours/theirs/both/edit, continue only when clean, abort, binary. UI is accessible, uses components/tokens, inline errors, and warns before navigating away mid-edit. Out of scope: three-way visual merge editor with word-level diffs, semantic/AI merge, conflicts outside rebases.
```

## Work

L

```text
A conflicted rebase is resolved in the browser by choosing or editing content per file, then continuing the rebase — no hand-editing git conflict markers.
```

### Rework

None.

## Promises

### P1

Outcome

```text
A conflicted rebase is resolved in the browser by choosing or editing content per file (ours/theirs/both/edit), then continued — no hand-editing git conflict markers.
```

#### Amendment

None.

### P2

Scenario

```text
Conflict state with per-file resolution flow
```

```text
a rebase is mid-flight on a change request
```

```text
the person opens the change request and its Files view
```

```text
the conflicted paths are listed with a per-file resolution flow; continue is blocked until all files are resolved and clean, abort restores state, and checks fire after continue
```

#### Amendment

None.

### P3

Scenario

```text
Real-git conflict coverage
```

```text
a conflicted rebase in a real git worktree
```

```text
the conflict-resolution endpoints and continue/abort are exercised
```

```text
single-file multi-hunk, add/add, resolve ours/theirs/both/edit, continue only when clean, abort, and binary conflicts are all covered by real-git tests
```

#### Amendment

None.

### P4

Outcome

```text
The raw text editor remains available as an advanced fallback, the UI meets accessibility basics, and navigating away mid-edit warns instead of losing content.
```

#### Amendment

None.

### P5

Outcome

```text
P1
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
P2
```

#### Amendment

None.

### P8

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

### S1

```text
Server endpoints expose the mid-flight rebase's conflict state: conflicted paths, per-file sides (base/ours/theirs, binary flag, parsed marker hunks), and a per-file resolve action (ours/theirs/both/edit) that stages the file safely (path jail, arg arrays, rebase-state verified).
```

#### Promises

P5

P6

#### Depends on

None.

#### Slice work

None.

### S2

```text
Continue rebase is refused until every unmerged path is staged and marker-free (named in the refusal); abort stays available and restores the branch tip; after a clean continue, checks fire and the rebase is recorded.
```

#### Promises

P7

#### Depends on

None.

#### Slice work

None.

### S3

```text
The Files tab shows the conflict state while rebasing: conflicted file list with per-file resolution actions (accept ours/theirs/both, edit), remaining conflict count, Continue disabled until none remain, Abort available; conflicted files are marked in the tree.
```

#### Promises

P5

P7

#### Depends on

None.

#### Slice work

None.

### S4

```text
The change request page shows the conflict state during a rebase with a link to settle it; the raw editor stays usable on conflicted files as the advanced fallback; navigating away with unsaved edits warns; controls are labelled and keyboard reachable.
```

#### Promises

P8

#### Depends on

None.

#### Slice work

None.
