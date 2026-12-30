# Architecture brief: concurrent\-editing

## Paradigm

object_oriented

## Shared records

None.

## Slices

### S4

#### Targets

tests\/worktree\_conflicts\.rs

Create

None.

database\/migrations\/2026\_12\_30\_000000\_create\_worktree\_file\_edits\_table\.rs

Create

None.

src\/models\/worktree\_file\_edit\.rs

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

src\/models\/mod\.rs

Extend

None.

tests\/worktree\_conflicts\.rs

#### Verification

```text
cargo test --test worktree_conflicts -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Two clients load the same file's content version; one saves; the other saves, renames, or deletes with the stale version
```

```text
The second write is refused 409 with the current version and a recovery path; a save with the current version (overwrite) or a reload succeeds; new-file creation refuses an existing path; last-writer metadata records saves and commits
```

```text
A stale write is accepted silently, or a normal save with the loaded version is refused
```

##### Promises

P7

#### Prefactoring

None.

#### Records

None.

### S5

#### Targets

tests\/worktree\_presence\.rs

Create

None.

database\/migrations\/2026\_12\_30\_000001\_create\_worktree\_presences\_table\.rs

Create

None.

src\/models\/worktree\_presence\.rs

Create

None.

src\/http\/handlers\/change\_request\_presence\.rs

Create

None.

src\/routes\/web\.rs

Extend

None.

src\/http\/handlers\/mod\.rs

Extend

None.

src\/http\/handlers\/change\_request\_files\.rs

Extend

None.

src\/models\/mod\.rs

Extend

None.

src\/support\/mod\.rs

Extend

None.

tests\/worktree\_presence\.rs

#### Verification

```text
cargo test --test worktree_presence -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
A person opens the Files page and heartbeats; another joins; time passes beyond the ~30s expiry
```

```text
The presence endpoints and the Files page props list active viewers only; after expiry (explicit clock advance) the viewer disappears; heartbeat failure is graceful
```

```text
An expired viewer still shows as present, or a live viewer is dropped
```

##### Promises

P8

#### Prefactoring

None.

#### Records

None.

### S6

#### Targets

tests\/e2e\/conflict\-ui\.mjs

Create

None.

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Extend

None.

tests\/e2e\/run\-all\.mjs

Extend

None.

tests\/e2e\/conflict\-ui\.mjs

#### Verification

```text
npm run test:e2e
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Two browser sessions open the same file in a change request; one saves; the other saves the stale buffer
```

```text
The stale save is refused inline: an accessible alert names the change with Reload latest and Overwrite with my version actions, the file is highlighted in the tree, and the dirty buffer survives; presence list and last-edited-by show on the page
```

```text
The stale save succeeds silently, or the alert offers no recovery action
```

##### Promises

P9

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
