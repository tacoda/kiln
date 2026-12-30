# Product brief: code\-browser

## Request

```text
GitHub issue tacoda/kiln#7: Browse repository code, commits, and branches in the browser. A person can open a repository, read files on any branch, browse commit history and a commit's diff, see who authored each commit, and follow a commit or change-request branch. Requirements: (1) Repository Code view (?tab=code, deep-linkable path): file tree for the selected ref (default branch), directory navigation and breadcrumbs, file viewer with line numbers, markdown preview toggle, image preview, binary download, size guard for huge text files (download instead); deep link to a file path; missing path/ref is a clean refusal; enforce RepositoryPolicy::view; reject path traversal. (2) Branches: list branches (default marked, short SHA, latest commit summary/time, link to browse at that ref); change-request branches link to their change request. (3) Commits: list recent commits on the selected ref (short SHA, subject, author name/email, relative/absolute date, link to commit); commit page shows metadata and the diff against its parent; the change-request page lists its commits (base..head). (4) Commit attribution: browser commits use the signed-in user's name/email (-c user.name/email); agent commits from kiln/agent steps use a distinct documented agent identity (kiln-agent <agent@kiln.local>); existing tests asserting the old kiln identity are updated; history views show authors. (5) Diff robustness: fix the hand-rolled diff parser or pass suitable git flags so renames, quoted paths and hunk headers don't break commit/CR diffs; merge-commit and root-commit diffs handle no parent cleanly. (6) Tests: real git fixture with branches, multiple files, commits, markdown/binary files; route permission tests; path traversal refusal; missing file; commit diff; CR commit list; author attribution for browser and agent commits; E2E browse smoke.
```

## Work

L

```text
Read hosted code in the browser
```

### Rework

None.

## Promises

### P1

Outcome

```text
A person can browse a repository's code in the browser on any branch: file tree, directory navigation, breadcrumbs, file viewer with line numbers, markdown and image previews, binary and oversized-file download, deep-linkable paths, with view permission enforced and path traversal refused
```

#### Amendment

None.

### P2

Outcome

```text
A person can browse branches and commit history with authors: branch list with default marked and change-request links, recent commits on a ref, a commit page with metadata and diff against its parent, and the change-request page listing its commits from base to head
```

#### Amendment

None.

### P3

Outcome

```text
Commits carry honest attribution: browser commits use the signed-in user's name and email, agent commits from kiln/agent steps use the documented kiln-agent identity, and history views show authors
```

#### Amendment

None.

### P4

Outcome

```text
Diffs render correctly for renames, quoted paths, binary files, hunk headers, and root or merge commits without a parent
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
P2
```

#### Amendment

None.

### P7

Outcome

```text
P3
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
Browse code: the Code tab and /code deep links show the tree and file viewer on any branch
```

#### Promises

P5

#### Depends on

None.

#### Slice work

M

```text
Read hosted code without cloning
```

##### Rework

None.

### S2

```text
Browse history: list branches and commits on a ref, open a commit's diff, see CR commits
```

#### Promises

P6

#### Depends on

None.

#### Slice work

M

```text
See what changed and who did it
```

##### Rework

None.

### S3

```text
Commit attribution: browser commit shows the signed-in user as author, agent commit shows kiln-agent
```

#### Promises

P7

#### Depends on

None.

#### Slice work

S

```text
Honest authorship in history
```

##### Rework

None.

### S4

```text
Diff robustness: renamed, quoted, binary, root and merge commit diffs render correctly
```

#### Promises

P8

#### Depends on

None.

#### Slice work

S

```text
Diffs that don't corrupt
```

##### Rework

None.
