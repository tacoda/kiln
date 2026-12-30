# Product brief: workflow\-page

## Request

```text
GitHub issue tacoda/kiln#20 — A workflow page: runs, schedule, status, and pause/resume. Outcome: every declared workflow has a home showing its definition, latest status, schedule, inputs and every run of it; workflows can be paused without editing the file. Requirements: (1) Workflow page reachable from each workflow card and deep-linkable by path, showing parsed definition summary (name, file path, triggers incl. branches/cron, inputs form, jobs/steps tree, concurrency, environment gates, review policy if present), parse error loudly with the file/name if broken, last run status with link, and a list of runs filtered to this workflow path (sha, branch, trigger, status, time; cap/paginate) linking to each run; manual workflows show the Run form here. (2) Pause/resume: persisted pause state per repository + workflow path (new table, migration, survives restarts). While paused: push/change_request/schedule triggers skip this workflow (not an error; no runs), manual Run is disabled with explanation; existing runs continue/finish; resuming allows starts again. Pausing/resuming requires write and records history; UI shows a paused badge on repo Workflows tab and workflow page. Deleting a workflow file leaves stale pause rows harmlessly; re-adding uses path state (document). (3) Navigation cleanup: repo Workflows tab cards link to the workflow page; repo Runs tab remains the all-workflows list; both show workflow name/path consistently. Tests: page props for valid/broken workflow; runs filtered by workflow; manual run works; paused workflow skipped by push/CR/schedule dispatch and manual refused; resume works; permissions; migration. Out of scope: editing definitions (#19), per-workflow permissions, deleting workflow files from this page.
```

## Work

L

```text
Every declared workflow has a home page with its definition, latest status, schedule, runs, and a pause/resume control
```

### Rework

None.

## Promises

### P1

Outcome

```text
Every declared workflow has a deep-linkable home page showing its parsed definition (name, path, triggers with branches/cron, inputs, jobs/steps, concurrency, environment gates, review policy), its parse error loudly when broken, its latest run status with a link, and its runs filtered to the workflow path (sha, branch, trigger, status, time, capped/paginated) linking to each run; manual workflows show the Run form there; repo Workflows tab cards and the Runs tab link to it consistently.
```

#### Amendment

None.

### P2

Outcome

```text
A workflow can be paused and resumed per repository + workflow path with persisted state (migration, survives restarts); while paused, push/change_request/schedule firings skip it silently (no runs, not an error) and manual Run is refused with an explanation while existing runs finish; resuming restores starts; pause/resume requires write, records history, shows a paused badge on the repo Workflows tab and the workflow page; stale pause rows from deleted files are harmless and re-adding the file reuses the path state.
```

#### Amendment

None.

### P3

Outcome

```text
The workflow page is the workflow home
```

#### Amendment

None.

### P4

Outcome

```text
Pause and resume gate every start path and persist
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
Open the workflow home page by path and read the parsed definition, latest run status, and the runs filtered to this workflow; manual workflows show the Run form
```

#### Promises

P3

P1

#### Depends on

None.

#### Slice work

M

```text
The workflow page renders definition, last run status, filtered runs, and the manual Run form
```

##### Rework

None.

### S2

```text
Pause a workflow from its page without editing the file, then resume; while paused, push/change_request/schedule dispatch skips it and manual Run is refused with an explanation; pause state persists and is recorded in history
```

#### Promises

P4

P2

#### Depends on

S1

#### Slice work

M

```text
Persisted, audited pause/resume gating all start paths
```

##### Rework

None.
