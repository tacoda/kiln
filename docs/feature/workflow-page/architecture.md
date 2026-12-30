# Architecture brief: workflow\-page

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Pause state is a workflow_pauses table keyed by (repository_id, path) with paused_at/paused_by — one row per paused file, surviving restarts. Rows are never deleted when a workflow file is deleted: a stale row only gates a path that no longer exists, and re-adding the same path finds its pause state again. Pause/resume are write-gated POST endpoints that also append workflow.paused / workflow.resumed journey events.
```
Governed slices: S1, S2

#### D2

```text
Pause gates every start path in one place: start_runs_multi skips paused paths for push/change_request dispatch and returns empty for a paused only_path (schedule), the scheduler tick skips paused files while still advancing last_fired_at (no backfill on resume), and the manual workflow-runs endpoint plus build re-run refuse with an explanation before dispatch. Existing runs are untouched and finish normally.
```
Governed slices: S1, S2

#### D3

```text
The workflow page is GET /repositories/{repository}/workflows/{*path}, registered after the static new and edit segments so those keep winning. It renders Workflows/Show with the parsed definition summary (triggers with branches/cron, inputs, jobs/steps tree, concurrency, review policy), the loud parse error naming the file, the latest run, and a 20-per-page paginated run list filtered to workflow_path. The repo Workflows tab cards and the Runs tab link to it; the Run form is a shared component used by both the card and the page.
```
Governed slices: S1

### Constraints

None.

### Reuse

None.

### Impact

None.

### Agreement

None.

### Not applicable

None.

### Boundaries

None.

### Observations

None.

### Equality

None.

### Constructors

None.

### Laws

None.

### Refuted

None.

### Claims

None.

### States

None.

### Models

None.

### Closure

None.

### Risks

None.

### Architectural tests

None.

### Contract tests

None.

## Slices

### S1

#### Targets

src\/http\/handlers\/workflows\.rs

Create

None.

resources\/js\/pages\/Workflows\/Show\.tsx

Create

None.

src\/routes\/web\.rs

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/workflows\.rs

Extend

None.

tests\/workflows\.rs

#### Verification

```text
cargo test --test workflows -- --test-threads=1 workflow_page
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /repositories/{repository}/workflows/{path} as a repository member
```

```text
Page props carry the definition summary (or the parse error with file name), last run with link, and runs filtered to the workflow path; cards on the repo Workflows tab link here
```

```text
Definition missing, parse error hidden, runs not filtered, or no link from the card
```

##### Promises

P3

P1

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

database\/migrations\/2026\_12\_30\_100000\_create\_workflow\_pauses\_table\.rs

Create

None.

src\/models\/workflow\_pause\.rs

Create

None.

src\/http\/handlers\/workflow\_pauses\.rs

Create

None.

src\/models\/mod\.rs

Extend

None.

src\/jobs\/after\_push\.rs

Extend

None.

src\/jobs\/due\_workflows\.rs

Extend

None.

src\/http\/handlers\/workflow\_runs\.rs

Extend

None.

src\/http\/handlers\/workflows\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

resources\/js\/pages\/Workflows\/Show\.tsx

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/workflows\.rs

Extend

None.

tests\/workflows\.rs

#### Verification

```text
cargo test --test workflows -- --test-threads=1 workflow_pause
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /repositories/{repository}/workflows/pause with path, then push/schedule/manual dispatch
```

```text
Paused workflow creates no runs on push, change_request, or schedule; manual run refused with explanation; resume restores starts; pause row persists; journey history records pause/resume; badge shows on repo tab and page
```

```text
Paused workflow still fires, manual run allowed while paused, state lost, or no history row
```

##### Promises

P4

P2

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
