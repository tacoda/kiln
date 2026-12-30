# Acceptance brief: workflow\-page

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

P3

```text
A member opening /repositories/{repo}/workflows/{path} sees the workflow name or path, its triggers with branches/cron, inputs, jobs/steps tree, concurrency and review policy, the latest run with a link, and a run list containing only that workflow's runs (sha, branch, trigger, status, time) linking to each run; a broken file shows its parse error naming the file; a manual workflow shows the Run form; the repo Workflows tab cards and the Runs tab link to the page and show the same name/path.
```

```text
The examiner judges the page through its rendered props and public routes in this packet; pixel-level layout polish is out of view.
```

yes

None.

None.

#### E2

##### Promises

P2

P4

```text
A write member can pause a workflow from its page without editing the file and resume it later: while paused, a paused badge shows on the repo Workflows tab and the workflow page, push, change request, and schedule firings create no runs for it, and a manual run is refused with an explanation; existing runs finish; after resume, starts work again; the pause still holds after the server restarts; pause and resume appear in the repository history; deleting the workflow file leaves the pause harmless, and re-adding the same file finds it paused again.
```

```text
Restart survival is judged from the migration/table plus the dispatch gating tests, not from an actual process restart in this packet.
```

yes

None.

None.

### Waivers

None.

## Charter

None.

## Examination

### E1

not_examined

#### Observations

```text
Probe kiln --help (declared command, workspace scratch): exits 0 and prints the verb list (migrate, serve, cache, db, feature, key, kiln:init, make, migrate:fresh, reverb:start...) with one-line descriptions. Probe kiln serve --help: exits 0, documents --host/--port/-q/-v/-n. EXA-1 satisfied: public help of the candidate verbs runs and says what each does. No CLI verb was added or changed by this feature; serve/migrate help unchanged in shape.

```

```text
Declared suite e2e run once via nwdes examine suite (kept output in workspace scratch/suite-output, exit 1): 1 of 4 specs passed (conflict-ui), 3 failed - core-loop "the entered prompt was lost when the dispatch was refused", responsive-shell "unread-notifications count of 2 (got 1)", rebase-conflict git-over-http clone. Control: the same 3 specs were run directly against an unmodified main build (main @ 3bb7975, own database, port 8001) and failed identically, so these failures are pre-existing/environmental (no LLM provider, notifications seeding, git-over-http host) and none of them touches the workflow page. The declared e2e suite contains no workflow-page spec, so it does not cover expectations E1/E2; the public packet carries no rendered props or routes for the workflow page either.

```

```text
unobservable from this packet: the public projection carries no rendered props or public routes for /repositories/{repo}/workflows/{path}, and the only declared suite (e2e) has no workflow-page spec, so the examiner cannot observe the page from the user's point of view here. Port-level evidence for the same expectation lives in the cargo oracle (tests/workflows.rs workflow-page tests assert the page props), outside this packet.

```

#### Waiver

None.

### E2

not_examined

#### Observations

```text
Probe kiln --help (declared command, workspace scratch): exits 0 and prints the verb list (migrate, serve, cache, db, feature, key, kiln:init, make, migrate:fresh, reverb:start...) with one-line descriptions. Probe kiln serve --help: exits 0, documents --host/--port/-q/-v/-n. EXA-1 satisfied: public help of the candidate verbs runs and says what each does. No CLI verb was added or changed by this feature; serve/migrate help unchanged in shape.

```

```text
Declared suite e2e run once via nwdes examine suite (kept output in workspace scratch/suite-output, exit 1): 1 of 4 specs passed (conflict-ui), 3 failed - core-loop "the entered prompt was lost when the dispatch was refused", responsive-shell "unread-notifications count of 2 (got 1)", rebase-conflict git-over-http clone. Control: the same 3 specs were run directly against an unmodified main build (main @ 3bb7975, own database, port 8001) and failed identically, so these failures are pre-existing/environmental (no LLM provider, notifications seeding, git-over-http host) and none of them touches the workflow page. The declared e2e suite contains no workflow-page spec, so it does not cover expectations E1/E2; the public packet carries no rendered props or routes for the workflow page either.

```

```text
unobservable from this packet: no rendered pause/resume controls, badges, or dispatch gating are reachable from the public projection or the declared e2e suite, so the examiner cannot observe E2 from the user's point of view here. Port-level evidence lives in the cargo oracle (pause/resume gating tests in tests/workflows.rs), outside this packet.

```

#### Waiver

None.
