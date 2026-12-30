# Acceptance brief: agent\-terminal\-outcomes

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

P2

```text
Duty agents open a change request only when their run actually changed files, and every agent step records its true terminal outcome (success, failure, or cancelled) rather than a generic completion.
```

```text
The oracle does not see runs whose session ends without any terminal event (e.g. killed externally), so a step that silently never records an outcome could still go unnoticed; nor can it see whether a no-change run was tempted to open a CR until such a run is observed end-to-end.
```

yes

None.

None.

#### E2

##### Promises

P3

P5

```text
Cancelling a build stops its running agents: the agent loop checks between LLM turns and tool calls, child processes are terminated, the run is recorded cancelled, locks and queue slots are freed, and no session stays running; a standalone agent session also offers writers a cancel action.
```

```text
The oracle cannot see inside an LLM turn that is already in flight at cancel time — cancellation is only observable at the next turn or tool-call boundary, so a turn that never returns is not covered by this promise.
```

yes

None.

None.

#### E3

##### Promises

P4

P6

```text
Build, agent-session and change-request pages link to each other in both directions, the cancelled state is styled with the shared StatusBadge components, and a standalone agent session shows writers a cancel action.
```

```text
The oracle reads data and rendered structure, not visual fidelity — it cannot see whether the cancelled badge is pixel-identical to the shared StatusBadge styling, only that the cancelled state is present and linked.
```

no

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
Public projection read once: README.md, docs/plan.md, docs/review.md. The projection index lists docs/feature/{account-admin,branches,code-browser,history,interface-system,review-requests,targeted-notifications} only — no docs/feature/agent-terminal-outcomes exists in the projection, so promises P1-P6 are grounded in README/plan/review alone (README: duty agents file work as a change request; every agent session archived at /sessions; a small JSON API shows a firing with its steps).
```

```text
Probe (batched call 3): 'kiln route:list --path cancels' prints POST /builds/{build}/cancels -> build_cancels::store and POST /agent-runs/{agent_run}/cancels -> agent_run_cancels::store. '--path agent-runs' prints POST /change-requests/{change_request}/agent-runs, POST /builds/{build}/agent-runs, GET|HEAD /agent-runs/{agent_run}, POST /agent-runs/{agent_run}/cancels. '--path builds' prints GET /builds/{build}, POST /builds/{build}/re-runs, POST /builds/{build}/cancels, POST /builds/{build}/deploy-approvals, POST /builds/{build}/agent-runs, POST /builds/{build}/agent-fix, GET /api/builds/{build}. So cancel actions for builds and standalone agent sessions exist as declared endpoints, and agent-run pages/creation are reachable from both build and change-request URIs.
```

```text
Declared suite e2e ran once to completion (kept output under scratch/suite-output, status "exit 1"): all 4 specs failed — core-loop.mjs: "the entered prompt was lost when the dispatch was refused" on /change-requests/2; conflict-ui.mjs: locator.click timeout waiting for button README.md on /change-requests/3/files (browser error "You must pass your app key when you instantiate Pusher"); responsive-shell.mjs: "/: the page does not share an unread-notifications count of 2 (got 1)" on /repositories/7?tab=members (it had rendered /, /search, /sessions, /notifications, /settings, /repositories/7 and palette destinations including sessions, but failed before its /agent-runs link steps); rebase-conflict.mjs: locator.click timeout for README.md on /change-requests/4/files (same Pusher browser error). No spec drives a build cancel, an agent-run cancel, a duty-agent run filing (or not filing) a change request, step terminal outcomes, or the build/session/CR page links and cancelled badge, so the suite neither confirms nor refutes E1/E2/E3.

```

```text
unobservable: no declared suite spec drives a duty-agent (file=true) run end-to-end — the e2e suite covers core-loop/conflict-ui/responsive-shell/rebase-conflict only and exited 1 before any agent-run step (O7) — and the declared command kiln cannot run an agent step in a probe (a server must be started by a suite; probe budget exhausted). The agent-run endpoints exist (POST /change-requests/{cr}/agent-runs, POST /builds/{build}/agent-runs, O4) and the projection grounds the promise (README: duty agents file work as a change request, O2), but neither CR-filing-only-on-changes nor per-step terminal outcomes were observable from the user's point of view.

```

#### Waiver

None.

### E2

not_examined

#### Observations

```text
Probe (batched call 2): 'kiln help workflow:cancel', 'kiln help workflow:show', 'kiln help workflow:list', 'kiln help route:list' each run and state what the verb does with its arguments and options (workflow:cancel: cancels runs by ID or filter, --status/--name/--attribute/--limit/--reason/--force, and the reason is shown by workflow:show; workflow:show prints a run with its steps, --json; route:list lists registered routes with --path/--method/--handler/--json filters). EXA-1: the public help of every CLI verb runs and says what the verb does.
```

```text
Probe (batched call 3): 'kiln route:list --path cancels' prints POST /builds/{build}/cancels -> build_cancels::store and POST /agent-runs/{agent_run}/cancels -> agent_run_cancels::store. '--path agent-runs' prints POST /change-requests/{change_request}/agent-runs, POST /builds/{build}/agent-runs, GET|HEAD /agent-runs/{agent_run}, POST /agent-runs/{agent_run}/cancels. '--path builds' prints GET /builds/{build}, POST /builds/{build}/re-runs, POST /builds/{build}/cancels, POST /builds/{build}/deploy-approvals, POST /builds/{build}/agent-runs, POST /builds/{build}/agent-fix, GET /api/builds/{build}. So cancel actions for builds and standalone agent sessions exist as declared endpoints, and agent-run pages/creation are reachable from both build and change-request URIs.
```

```text
Declared suite e2e ran once to completion (kept output under scratch/suite-output, status "exit 1"): all 4 specs failed — core-loop.mjs: "the entered prompt was lost when the dispatch was refused" on /change-requests/2; conflict-ui.mjs: locator.click timeout waiting for button README.md on /change-requests/3/files (browser error "You must pass your app key when you instantiate Pusher"); responsive-shell.mjs: "/: the page does not share an unread-notifications count of 2 (got 1)" on /repositories/7?tab=members (it had rendered /, /search, /sessions, /notifications, /settings, /repositories/7 and palette destinations including sessions, but failed before its /agent-runs link steps); rebase-conflict.mjs: locator.click timeout for README.md on /change-requests/4/files (same Pusher browser error). No spec drives a build cancel, an agent-run cancel, a duty-agent run filing (or not filing) a change request, step terminal outcomes, or the build/session/CR page links and cancelled badge, so the suite neither confirms nor refutes E1/E2/E3.

```

```text
unobservable: the cancel actions exist as declared endpoints and CLI verb — POST /builds/{build}/cancels, POST /agent-runs/{agent_run}/cancels (O4) and kiln workflow:cancel with --reason shown by workflow:show (O3) — but no declared suite spec cancels a build or a standalone session during an in-flight agent run (the e2e suite exited 1 without any cancel step, O7), and a probe cannot start the server or an agent loop, so the agent loop stopping between turns/tool calls, child-process termination, the run recorded cancelled with reason, and locks/queue slots freed were not observable from the user's point of view.

```

#### Waiver

None.

### E3

not_examined

#### Observations

```text
Probe (batched call 3): 'kiln route:list --path cancels' prints POST /builds/{build}/cancels -> build_cancels::store and POST /agent-runs/{agent_run}/cancels -> agent_run_cancels::store. '--path agent-runs' prints POST /change-requests/{change_request}/agent-runs, POST /builds/{build}/agent-runs, GET|HEAD /agent-runs/{agent_run}, POST /agent-runs/{agent_run}/cancels. '--path builds' prints GET /builds/{build}, POST /builds/{build}/re-runs, POST /builds/{build}/cancels, POST /builds/{build}/deploy-approvals, POST /builds/{build}/agent-runs, POST /builds/{build}/agent-fix, GET /api/builds/{build}. So cancel actions for builds and standalone agent sessions exist as declared endpoints, and agent-run pages/creation are reachable from both build and change-request URIs.
```

```text
Declared suite e2e ran once to completion (kept output under scratch/suite-output, status "exit 1"): all 4 specs failed — core-loop.mjs: "the entered prompt was lost when the dispatch was refused" on /change-requests/2; conflict-ui.mjs: locator.click timeout waiting for button README.md on /change-requests/3/files (browser error "You must pass your app key when you instantiate Pusher"); responsive-shell.mjs: "/: the page does not share an unread-notifications count of 2 (got 1)" on /repositories/7?tab=members (it had rendered /, /search, /sessions, /notifications, /settings, /repositories/7 and palette destinations including sessions, but failed before its /agent-runs link steps); rebase-conflict.mjs: locator.click timeout for README.md on /change-requests/4/files (same Pusher browser error). No spec drives a build cancel, an agent-run cancel, a duty-agent run filing (or not filing) a change request, step terminal outcomes, or the build/session/CR page links and cancelled badge, so the suite neither confirms nor refutes E1/E2/E3.

```

```text
unobservable: the page routes and cancel endpoints exist (GET /builds/{build}, GET /agent-runs/{agent_run}, POST /agent-runs/{agent_run}/cancels, POST /builds/{build}/agent-runs, POST /change-requests/{change_request}/agent-runs, O4), but the rendered pages were not observable — the only suite that renders pages (e2e) exited 1 before its /agent-runs link steps and asserts none of the two-way links, the cancelled StatusBadge styling, or the writer-only cancel action (O7), and CLI probes cannot fetch pages — so "links both ways, cancelled styled via StatusBadge, cancel action shown to writers" could not be judged from the user's point of view.

```

#### Waiver

None.
