# Architecture brief: guided\-conflict\-resolution

## Paradigm

procedural

## Shared records

None.

## Slices

### S1

#### Targets

src\/support\/worktree\.rs

Extend

None.

src\/http\/handlers\/change\_request\_files\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

tests\/conflict\_resolution\.rs

#### Verification

```text
cargo test --test conflict_resolution -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST a rebase that conflicts, then GET files/conflict and POST files/resolve for a conflicted path
```

```text
conflict state lists sides, hunks, binary flag and remaining paths; resolve ours/theirs/both/edit stages the file and shrinks the conflict list
```

```text
resolve succeeds without a rebase in progress, stages a path outside the worktree, or leaves markers after an edit
```

##### Promises

P5

P6

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

src\/support\/worktree\.rs

Extend

None.

src\/http\/handlers\/change\_request\_rebases\.rs

Extend

None.

tests\/conflict\_resolution\.rs

#### Verification

```text
cargo test --test conflict_resolution continue_is_refused -- --test-threads=1 && cargo test --test conflict_resolution abort_after -- --test-threads=1 && cargo test --test rebases -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
resolve only some conflicted files, then POST rebases/continue; then resolve all and continue; abort mid-flight
```

```text
continue returns 409 naming the unsettled files until all are resolved, then finishes and fires checks; abort restores the original tip
```

```text
continue succeeds while a conflicted file still carries markers or is unstaged
```

##### Promises

P7

#### Prefactoring

None.

#### Records

None.

### S3

#### Targets

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Extend

None.

src\/http\/handlers\/change\_request\_files\.rs

Extend

None.

tests\/conflict\_resolution\.rs

#### Verification

```text
npm run types:check && npm run check && npm run build && cargo test --test conflict_resolution -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
open the files tab of a change request whose rebase is mid-flight and click a conflicted file
```

```text
the conflict list renders, the resolution panel shows sides/hunks with accept ours/theirs/both/edit actions, and Continue is disabled until the list is empty
```

```text
continue is enabled while conflicted files remain, or a resolution is offered for a binary file beyond one side
```

##### Promises

P5

P7

#### Prefactoring

None.

#### Records

None.

### S4

#### Targets

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

None.

src\/http\/handlers\/change\_requests\.rs

Extend

None.

tests\/conflict\_resolution\.rs

#### Verification

```text
npm run types:check && npm run check && cargo test --test change_requests -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
open the change request page while its rebase is mid-flight
```

```text
a conflict banner names the conflicted files and links to the files tab; Rebase is disabled while mid-flight; unsaved edits warn on navigation
```

```text
the change request page shows no conflict state during a mid-flight rebase
```

##### Promises

P8

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
