# Kiln plan and backlog — locked 2026-12-11

## Locked decisions

Read from the owner's "1.": option A / recommended for all six decisions.

| ID | Decision | Locked choice |
|---|---|---|
| D1 | Tenancy / trust | Single trusted team behind a boundary for v1. Sandbox before untrusted writers. |
| D2 | Run model | One run per workflow invocation. A run names its workflow. |
| D3 | Agent steps | Blocking, with timeout/cancel and terminal status. |
| D4 | Team scope | Members + invite/roles + close/reject in v1. |
| D5 | Evidence policy | Approvals bound to a sha; no self-approval; direct trunk pushes blocked. |
| D6 | Runner and secrets | Env allowlist + masking + non-root + job secrets now. |

Secondary defaults locked unless changed: warm kiln palette everywhere; read-only
responsive mobile; floor plan rescoped to a linked module map; legacy `commands`
migrated to workflows and removed; `base_url` honored and OpenAI removed until
implemented; backups/readiness/restart/TLS docs in the team-ready bar.


## Progress — 2026-12-11 (first Phase 0 increment)

Done and tested:

- Browser editor contract: worktree files serialize as objects; the tree
  renders names grouped by directory; binary files are detected.
- Editor save: `dirty` is set on change; unsaved guard; load errors are shown.
- Repository bootstrap: new repositories seed a README and starter
  `.kiln/workflows/ci.toml`; the first change request can be cut from `HEAD`.
- Import: clones into a fresh directory, configures the bare repo, installs
  the trunk hook, and cleans up on failure.
- Change request creation is atomic; a failed branch/worktree removes the row.
- Close/abandon change request: removes worktree/branch, marks `Closed`,
  records the journey.
- Missing worktree: Files renders a recreate action; Diff/Plan refuse cleanly.
- Process safety: shell commands do not inherit the app environment; explicit
  timeouts; console failures write a failed row; console job timeout is 2h.
- Live channels: console and agent-run channels are authorized; read-only UI
  no longer shows write forms; issue state changes require write.
- Evidence: approvals store the commit sha; a new tip makes them stale; the
  author cannot self-approve; approvals require a passing firing at the tip.
- Trunk protection: pre-receive hook plus HTTP receive-pack rejection for the
  default branch.
- Members: invite an existing account by email, list/remove, roles; admin-only.
- Workflow builder: a browser form creates a workflow through a change
  request, writes the exact TOML, validates it, and records a config check.
- File delete/rename in the worktree, with confirmation on delete.
- Browser E2E (`npm run test:e2e`): register, create a repo, open a CR, edit
  README, save, commit, wait for the firing, and land. It found and fixed a
  client-side lazy-prop crash: the build and agent pages now render a loading
  state, and the cone falls back to `pending` for an unknown status.
- Container: runs as a non-root user; compose has restart policies and a
  migrate gate. The runtime image still lacks language toolchains (O-06).
- Tests added: approvals (3), files contract, seed repo, missing worktree,
  environment leak, read-only issue state, members (2), workflow builder (2),
  trunk parser, file rename/delete, and the browser E2E. The full suite is 102
  tests and green; `cargo clippy -D warnings`, `tsc --noEmit`, `vp check`, and
  `npm run build` pass.

Remaining in Phase 0: the workflow builder's edit-existing/raw-TOML mode
(F-27) and a real import test against a reachable source. Phase 0's defined
exit is green; Phase 1 starts with workflow identity and one run per workflow.


## Progress — Phase 1 (started)

Done and tested:

- **One run per workflow.** `builds` now carries `workflow_path` and
  `workflow_name`; a push, change request, manual run, schedule, or re-run
  starts one run per matching workflow file instead of merging every file into
  one firing.
- **Manual and scheduled runs are isolated.** A manual run fires exactly the
  selected workflow; a scheduled workflow creates its own run.
- **Broken workflows are isolated.** A file that does not parse fails its own
  run with the file named; the other workflows still run.
- **Legacy command runs remain** as the fallback when no workflow matches and
  the repository has `commands`.
- **Re-runs stay with their workflow.** Re-running a run parses and runs the
  same workflow path.
- **Agent steps now block.** A `kiln/agent` step runs the session inline, keeps
  the build step running until the session ends, and fails the build when the
  agent fails. The step records the agent's result or failure reason.
- **Gated and deploy jobs stay in the `needs` graph.** A job that needs a
  person-gated job waits for the decision; plain jobs still run in parallel
  waves, and gated jobs run by themselves so the run can suspend safely.
- **Environment secrets are masked in logs (first slice).** Values whose
  environment names look like credentials (`TOKEN`, `SECRET`, `PASSWORD`,
  `KEY`, `CREDENTIAL`, `AUTH`) are replaced with `[redacted]` in the live
  stream and the stored step log. A later slice adds an explicit secret flag.
- **Job outputs and artifacts.** A job can declare `outputs = { version = "VERSION" }`
  and `artifacts = ["dist"]`. Dependent jobs receive `NEEDS_<JOB>_<NAME>`;
  artifacts are copied into the run's store, listed on the run page, and
  downloadable. The workflow builder has fields for both; retention prunes
  them with the run.
- **Cancel and per-job timeout (first slice).** A queued or running run can be
  cancelled from its page; the workflow is stopped and pending/running steps
  are marked cancelled. A job can set `timeout_minutes`; plain job steps fail
  when they exceed it. Gated jobs keep waiting for their decision, and
  concurrency groups are still open.
- **The run page reads as a factory timeline.** Steps are grouped by job on a
  vertical rail, each job shows its step count and status, and the workflow
  path sits under the run header. Sessions, outputs, artifacts, gates, and
  actions stay on the same page.
- **Concurrency groups.** A workflow can set `concurrency = "name"`. One run
  in a repository's group runs at a time; later runs stay queued and the next
  one starts when the active run finishes or is cancelled. A lock older than
  two hours is treated as stale.
- **Explicit secrets and environment variables for any job.** An environment
  variable line can be `secret:KEY=value`; the value is masked in logs. Names
  that look like credentials are still masked automatically. A normal job can
  name `environment_vars = "staging"` to receive the environment without
  becoming a deploy gate.
- **Provider auth (first slice).** The Anthropic-compatible base URL is
  honored from the user or `ANTHROPIC_BASE_URL`; settings show the stored
  provider, base URL, and model; the OpenAI choice is removed until an OpenAI
  message path exists. An agent step can override the model with
  `with = { prompt = "...", model = "..." }`. Repo-level provider credentials
  remain open.
- **The UI names the workflow** on the run page and in the repository's run
  list.

Tests added: two workflows on one push produce two runs; a manual run fires
only the selected workflow; a broken workflow fails its own run and leaves the
others; a re-run stays with its workflow; a failed agent step fails its build
after the job's retries; a job that needs a person-gated job waits for the
decision; a job passes an output and its artifacts are kept and downloadable;
a queued run cancels; a job parses its timeout; a concurrency group holds one
lock at a time; a normal job uses an environment and masks an explicit secret;
an agent step names its model. The full suite is 115 tests and green; the
browser E2E still passes.

Next in Phase 1:

1. **F-20 repo-level provider**: a repository-owned credential that agent
   steps prefer, falling back to the dispatcher's connection.
2. **F-17/18 transcript and search redaction**: carry the secret mask into
   agent transcripts, search excerpts, and error messages.

## Guiding constraints

1. **One workflow = one factory run.** A `Build` (rename later to `Run`) carries
   the workflow path/name, trigger, inputs, jobs, logs, and evidence.
2. **The record must be true.** An approval, agent report, firing, and landing
   all refer to one exact commit.
3. **The browser is the primary surface.** Any core action reachable only by
   terminal is a bug.
4. **A write member is not a host operator.** Until a container sandbox exists,
   the environment allowlist and non-root user are mandatory.
5. **No new surface before the core loop is green.** Members and close/reject
   are the only new surfaces in Phase 0.

## Backlog format

Each item: ID, outcome, acceptance criteria, dependencies, effort, findings.
Effort: S (<1 day), M (1–3 days), L (1+ week).

---

# Phase 0 — Make the core loop real

Goal: a new user can go from registration to a landed change with no terminal,
and the trust boundary holds.

## Epic 0.1 — Browser editor

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| P0-01 | File contract matches | The Files page renders each worktree file with its name; selecting it loads its content. Add a test that asserts the DOM contains `.kiln/workflows/ci.toml`. | — | S | P0-2 |
| P0-02 | Save works | Typing in the editor enables Save; save writes the worktree; a refresh shows the content; the unsaved indicator appears and clears. E2E: type, save, reload, content persists. | P0-01 | S | P0-1 |
| P0-03 | File tree is usable | Files group by directory (or a flat list with clear paths), show names, and detect binary files; a 1 MB+ text file is not loaded into the editor. | P0-01 | S/M | U-6 |
| P0-04 | Delete/rename | Delete asks for confirmation; rename updates the path; both work in the worktree and appear in git status. | P0-01 | M | U-6 |

## Epic 0.2 — Bootstrap and recovery

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| P0-05 | Seed a repo | Creating a repo writes an initial commit with `README.md` and `.kiln/workflows/ci.toml` (from the form's commands or a default), so the first CR can be cut from `HEAD`. | — | S/M | P0-3 |
| P0-06 | Import works | Import clones to a temp dir and moves it into place (or skips pre-init); a failed clone leaves no row/dir; a successful import records the journey event. Real-git test, not a fake. | — | S/M | P0-3, E-7 |
| P0-07 | CR creation is atomic | If branch or worktree creation fails, the CR row is deleted or marked failed; no zombie. Test: force a branch failure and assert no open CR. | P0-05 | S | P0-3, E-1 |
| P0-08 | Close/abandon | A close action removes the worktree and branch, sets `Closed`, records a journey event, and removes the CR from Land/list. | P0-07 | S/M | T-3, P0-7 |
| P0-09 | Missing worktree | Files/Diff/Plan return a clean refusal with a "recreate worktree" action; no 500 and no absolute path. | P0-07 | S | P0-7 |

## Epic 0.3 — Process safety

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| P0-10 | Env allowlist | Every `sh -c` receives only a fixed allowlist plus explicit `INPUT_*`, `ENV_*`, and secret values. A test runs `env` and asserts no `APP_KEY`/`DATABASE_URL`/provider keys. | — | S | P0-5 |
| P0-11 | Timeouts and failures | A per-step timeout/forever is explicit; a 90-second command completes; a killed command writes `failed` + the error to the step/console row. Test both. | — | S | P0-4 |
| P0-12 | Non-root runtime | Docker runs as a dedicated non-root user; compose sets memory/CPU/PID limits; the app can still read/write its volumes. | — | S/M | P0-6, E-8 |

## Epic 0.4 — Trust boundary and UI truth

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| P0-13 | Live channels | `console.{id}` and `agent-runs.{id}` are authorized like `builds.{id}`; console output and agent lines stream; a non-member gets 403. | — | S | I-4 |
| P0-14 | Read-only UI | Read members do not see comment/land/agent/dispatch forms; issue state changes require write; a forged request gets 403. | — | S | T-5 |
| P0-15 | Evidence binding | Approval stores `build_id`/`sha`; a new commit makes it stale; the author cannot approve their own CR; land refuses a stale approval. Tests for all three. | P0-08 | S/M | P0-10 |
| P0-16 | Trunk protection | A direct push to the default branch is rejected (server hook); document the local-git path. Test with a real push. | — | S/M | P0-8, T-10 |
| P0-17 | Members | Invite by email, list, remove, assign `read`/`write`/`admin`; the invited user can see the repo; a non-member cannot. | — | M | T-1 |
| P0-18 | Issue close fix | The close/reopen button sends `state`; the issue state changes. | — | S | T-5 |
| P0-19 | E2E core loop | Playwright test: register, create repo, open CR, select file, edit, save, commit, see firing, land. Runs in CI. | P0-01..P0-15 | M | E-7 |

## Phase 0 exit criteria

- A new user completes the loop with no terminal.
- A 90-second command passes; a failing command shows the error.
- Console logs contain no app secrets.
- A read-only member cannot change state or submit write forms.
- An author cannot self-approve; a new commit invalidates approval.
- A direct trunk push is rejected.
- Missing worktrees do not 500.

---

# Phase 1 — Make it a factory

Goal: one workflow invocation = one run, with real job/agent semantics and
credential plumbing.

## Epic 1.1 — Workflow identity

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| F-01 | Run names its workflow | Add `workflow_path`/`workflow_name` to the run record; the run page shows it; the repo page links to it. | Phase 0 | S/M | F-1, I-8 |
| F-02 | One run per workflow | A push/change/manual/schedule creates one run per matching workflow file, not a union. Test: two files with `on = ["push"]` produce two runs. | F-01 | M | F-1 |
| F-03 | Manual targets one | The Run form validates and runs exactly the selected workflow. Test: two manual files, one Run fires one. | F-02 | S | F-1 |
| F-04 | Schedule isolation | Each scheduled workflow creates its own run; no duplicate runs of other scheduled jobs. | F-02 | M | F-1 |
| F-05 | Unique identity | Steps are keyed by workflow/job/step; duplicate names are rejected at parse time; `needs` are validated against the same file. | F-02 | S/M | F-2 |

## Epic 1.2 — Dependency graph and gates

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| F-06 | Gates suspend in graph | Gated and deploy jobs stay in the graph; a job that `needs` a gated job waits for its decision; cycles/missing names fail at parse. Test both. | F-05 | M | F-4 |
| F-07 | Agent steps block | A `kiln/agent` step is `running` until the session ends; success/failure/timeout updates the run; `required` fails the run. Tests for success, failure, timeout. | F-06 | M | P0-9, F-3 |
| F-08 | Agent retry/cancel | A failed agent step can retry with a bounded count; a running run can be cancelled; the child process group is killed. | F-07 | M | F-3, F-7 |

## Epic 1.3 — Runner capabilities

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| F-09 | Job outputs | A step/job can emit named outputs; later jobs can read them; outputs are on the run page. | F-06 | M | F-6 |
| F-10 | Artifacts | A step can upload files; the run page lists/downloads them; retention applies. | F-06 | M | F-6 |
| F-11 | Cancel/timeout/concurrency | Runs/jobs can be cancelled; per-job timeout; a concurrency group serializes matching runs. | F-07 | M | F-7 |
| F-12 | Service containers | A job can declare a service (e.g. Postgres/Redis) and receives connection env; tested with one service. | F-10 | M/L | F-6 |
| F-13 | Run timeline | The run page is a timeline of workflow, jobs, steps, agents, gates, artifacts, and the CR/commit; no flat step list. | F-01..F-10 | M | F-9, I-1 |

## Epic 1.4 — Duty agents

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| F-14 | File only real work | A filing agent opens the CR after changes exist (or commits to a temp branch); no changes/failure leaves no open CR. | F-07 | S/M | F-5 |
| F-15 | Link the factory | The run links to the CR it filed; the CR links back to the run/session. | F-14 | S | F-5 |

## Epic 1.5 — Secrets, environments, provider auth

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| F-16 | Job/workflow secrets | Secrets can be scoped to repo/workflow/job/environment; any job can receive `ENV_*`/`SECRET_*`; values are never serialized to the page. | Phase 0 | M | S-1 |
| F-17 | Masking | Known secret values are redacted from logs, transcripts, search, and errors; a test echoes a secret and asserts the output is masked. | F-16 | M | S-2 |
| F-18 | Secret ownership/audit | Only admins can create/rotate/delete secrets; every change is a journey/audit event; per-key edit avoids wiping all. | F-16 | M | S-3 |
| F-19 | Environment protection | An environment can require reviewers, a concurrency lock, and record a rollback; production deploy refuses without them. | F-16 | M | S-8 |
| F-20 | Provider auth | `base_url` is honored; OpenAI is removed until implemented; a repo-level provider and per-workflow model are available. Test with a local mock endpoint. | — | M | S-4, T-5 |
| F-21 | MCP auth | MCP servers support auth headers/OAuth; secrets are encrypted per server; a call uses them. | F-16 | M | S-5 |
| F-22 | Git/private import auth | Private imports and skill/plugin installs can use a stored token; App/OAuth/SSH is scoped and expiring. | F-18 | M/L | S-6 |
| F-23 | Registry/cloud auth | A job can use package/container registry credentials and cloud OIDC without ambient env. | F-16 | M/L | S-7 |
| F-26 | Workflow builder | A browser form creates or updates a workflow: name, triggers, jobs, run/agent/person steps; the TOML preview is exact; save creates a CR, writes the file, and lands with a config check. No TOML hand-editing required. | F-01 | M | PM/T-2 |
| F-27 | Edit existing workflow | The same form opens an existing `.kiln/workflows/*.toml`, parses it back into fields, and updates it through a CR. A raw TOML mode is available for advanced shapes (inputs, branches). | F-26 | M | PM/T-2 |

## Epic 1.6 — Retention and observability

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| F-24 | Retention | Worktrees, console logs, and old run artifacts are pruned by a stated policy; abandoned CRs are closed. | P0-08 | M | I-5 |
| F-25 | Readiness/metrics | `/up` checks the DB; metrics expose queue depth, run count/duration, worker heartbeat; a wedged worker is visible. | — | M | E-10 |

## Phase 1 exit criteria

- Two workflows in one repo produce two independent runs.
- A manual run fires only the selected workflow.
- A required agent failure fails the run.
- A job that needs a gated job waits for the decision.
- A run page reads as a complete factory timeline.
- A secret echoed by a step is masked.
- An admin can rotate one secret without wiping the rest.

---

# Phase 2 — Make it a forge

Goal: a team can join, review, decline, and operate repositories.

| ID | Outcome | Acceptance criteria | Deps | Effort | Findings |
|---|---|---|---|---|---|
| T-01 | Repo settings | Rename/description/commands/workflow editing; changes are audited. | Phase 0 | M | T-2 |
| T-02 | Repo lifecycle | Delete/transfer/archive/leave; owner/admin only; confirmation. | T-01 | M | T-2 |
| T-03 | Mirror UI | Add/edit/disable/status/last sync; fix the `host/owner/repo` format; a failed sync is visible. | P0-06 | M | T-2, S-6 |
| T-04 | Review flow | Request review, code owners, configurable approver count; a request notifies the named reviewer. | P0-15 | M | T-9 |
| T-05 | Reject/close | A reviewer can reject with a reason; the CR closes and records the reason. | P0-08 | S | T-3 |
| T-06 | Commit history | Browser commits carry the user identity; the CR shows a commit list with authors. | P0-02 | S/M | I-7 |
| T-07 | Notifications | Party-to scoping; links; unread badge; per-event preferences; queued email; SMTP config. | — | M | T-6 |
| T-08 | Search | Console hits render; excerpts center the match; pagination/filters. | — | S/M | I-3 |
| T-09 | Account/admin | Password change/reset; registration control/domain allowlist; instance admin. | — | M | T-4, T-7 |
| T-10 | Branch protection | Protected trunk/non-FF rules; force-push rejected; bypass is audited. | P0-16 | S/M | T-10 |
| T-11 | Concurrent editing | Presence indicator and stale-edit warning in a shared worktree. | P0-02 | M | T-8 |
| T-12 | API/docs | OpenAPI or a hand-written reference for the small API. | — | S | PM |

---

# Phase 3 — Operate it

| ID | Outcome | Acceptance criteria | Effort |
|---|---|---|---|
| O-01 | Backup/restore | `backup.sh` dumps Postgres + storage + key; a restore runbook is tested; key-loss warning is prominent. | S |
| O-02 | Compose hardening | Restart policy, `migrate` dependency, generated secrets, TLS sample, healthchecks. | S/M |
| O-03 | Metrics/tracing | Prometheus endpoint + OTLP; dashboards for queue/run health. | M |
| O-04 | Retention/quotas | Per-repo disk quotas, run retention, rate limits. | M |
| O-05 | Audit | Secret access, membership changes, direct pushes, admin actions. | M |
| O-06 | Runner toolchains | The app image ships only `git`; `cargo`/`npm`/language tools are absent, so Docker builds cannot run the advertised checks. Ship a runner image or document host tools and mount them. | M |

---

# Phase 4 — Polish and differentiate

| ID | Outcome | Acceptance criteria | Effort |
|---|---|---|---|
| U-01 | One palette | Warm kiln tokens everywhere; muted text >= 4.5:1. | M |
| U-02 | Responsive shell | Read-only pages fit 390px without horizontal scroll. | M |
| U-03 | Accessibility | Labels, `aria-describedby`, focus states, keyboard diff comments, one `<main>`. | M |
| U-04 | Dashboard IA | Repos + open changes first; New repository behind a button; no journey feed. | S |
| U-05 | CR IA | Primary tabs for worktree/diff/plan; visible evidence; collapsed history. | S |
| U-06 | Floor map | Link it; rescope to "module map"; add a language-agnostic file map. | S/M |
| U-07 | Build page | Job grouping; CR/repo links; dial only while running; approval reason/role. | S |
| U-08 | Settings | Prefill stored values; test connection; password; security warnings; section nav. | M |
| U-09 | Errors | Human-sized refusals; contextual links; no absolute paths. | S |
| U-10 | Terminology/README | One term per concept; align claims with shipped routes. | S |
| U-11 | Onboarding | One-click demo repo with a seeded firing. | M |
| U-12 | Coal bed | Fix `ember.status`; add labels/tooltips/legend. | S |

---

# First sprint (2 weeks)

Ordered by dependency:

1. P0-01, P0-02, P0-03, P0-04 — editor.
2. P0-05, P0-06, P0-07, P0-08, P0-09 — bootstrap/recovery.
3. P0-10, P0-11, P0-12 — process safety.
4. P0-13, P0-14, P0-15, P0-16, P0-18 — trust/UI truth.
5. P0-17 — members (if the sprint has room).
6. P0-19 — E2E test; wire it into CI.

Do not start Phase 1 until **P0-19 is green** and the Phase 0 exit criteria hold.

---

# Explicit cuts for now

- No orgs/SSO, issue labels/assignees/milestones, branch-protection UI, or
  public API expansion.
- No floor-plan generalization, matrix jobs, caching, remote artifacts, or
  mobile editing.
- No external secret manager (Vault/1Password/SOPS) until the built-in model is
  stable.
- No OpenAI path until it is actually implemented.
- No multi-tenant sandbox until D1 changes; env allowlist + non-root is the
  interim boundary.

# Risk register

| Risk | Mitigation |
|---|---|
| Workflow identity refactor touches runs/jobs/steps/tests | Do it first in Phase 1; additive schema columns; one migration. |
| Blocking agents slow builds | Add timeout/cancel and retries before enabling `required` by default. |
| Sandbox is large | Ship env allowlist + non-root now; container later; document the boundary. |
| Approval sha binding adds friction | Show "approval is for commit X" and offer re-approve. |
| Direct-push block surprises local-git users | Document and provide an explicit admin bypass with audit. |
| Forward-only migrations | Additive columns/tables; no destructive changes; schema snapshot. |

# Definition of done for the core promise

- One workflow = one run, with logs, jobs, agents, gates, and artifacts on one page.
- A run cannot pass with a failed required agent.
- A change lands only on the exact commit whose approval + firing are current.
- A direct push cannot bypass that.
- A new user can complete the loop in the browser.
- A secret echoed by a job is masked.
- A read-only member cannot change state.
