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

None.

## ADRs

None.
