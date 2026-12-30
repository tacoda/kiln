# Architecture brief: code\-browser

## Paradigm

procedural

## Shared records

None.

## Slices

### S1

#### Targets

src\/http\/handlers\/code\.rs

Create

None.

resources\/js\/pages\/Code\/Show\.tsx

Create

None.

tests\/code\_browser\.rs

Create

None.

src\/support\/git\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

src\/http\/handlers\/mod\.rs

Extend

None.

src\/http\/handlers\/repositories\.rs

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/code\_browser\.rs

#### Verification

```text
cargo test --test code_browser -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /repositories/:id?tab=code and /repositories/:id/code/<path>?ref=<branch>
```

```text
Tree entries, breadcrumbs, file content with line numbers, markdown/image/binary handling, size guard, download
```

```text
Missing tree, missing file viewer, traversal accepted, or permission bypass
```

##### Promises

P5

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

src\/http\/handlers\/commits\.rs

Create

None.

resources\/js\/pages\/Commits\/Show\.tsx

Create

None.

tests\/commits\.rs

Create

None.

src\/support\/git\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

src\/http\/handlers\/mod\.rs

Extend

None.

src\/http\/handlers\/branches\.rs

Extend

None.

src\/http\/handlers\/change\_requests\.rs

Extend

None.

resources\/js\/pages\/Branches\/Show\.tsx

Extend

None.

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

None.

tests\/commits\.rs

#### Verification

```text
cargo test --test commits -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /repositories/:id/commits/<branch>, /repositories/:id/commit/<sha>, /change-requests/:id
```

```text
Commit list with authors and links, commit page with metadata and parent diff, CR page lists base..head commits
```

```text
Missing commit list, wrong diff, missing authors, or CR without commits
```

##### Promises

P6

#### Prefactoring

None.

#### Records

None.

### S3

#### Targets

tests\/attribution\.rs

Create

None.

src\/support\/worktree\.rs

Extend

None.

src\/support\/mod\.rs

Extend

None.

src\/http\/handlers\/change\_request\_files\.rs

Extend

None.

src\/http\/handlers\/change\_request\_rebases\.rs

Extend

None.

src\/workflows\/agent\_session\.rs

Extend

None.

tests\/attribution\.rs

#### Verification

```text
cargo test --test attribution -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /change-requests/:id/files/commit by a user; kiln/agent step with file = true
```

```text
git log author is the user's name/email for browser commits and kiln-agent <agent@kiln.local> for agent commits
```

```text
Browser commit authored as kiln, or agent commit without the agent identity
```

##### Promises

P7

#### Prefactoring

None.

#### Records

None.

### S4

#### Targets

src\/support\/worktree\.rs

Extend

None.

src\/support\/git\.rs

Extend

None.

src\/support\/mod\.rs

Extend

None.

tests\/diffs\.rs

Extend

None.

tests\/diffs\.rs

#### Verification

```text
cargo test --test diffs -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
git diff output with renames, quoted paths, binary files, root and merge commits
```

```text
parse_diff and commit diffs attribute every line to the right file with correct paths and line numbers
```

```text
A renamed, quoted, or binary file corrupts the file list or line numbers
```

##### Promises

P8

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
