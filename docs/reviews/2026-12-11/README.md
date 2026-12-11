# Kiln review and plan — 2026-12-11

Six independent reviews (software engineer, product manager, solo user, team user,
platform engineer, UX designer) plus a hands-on pass against a live instance.
Raw reports: `docs/reviews/2026-12-11/raw/`.

## How this was done

- Ran the app from `target/debug/kiln` with a queue worker and Reverb on
  `127.0.0.1:8000` and `:8080`.
- Used `coach@kiln.test` (created for this review) and the existing accounts.
- Exercised the live app with Playwright at 1440x900 and 390x844, read the
  source and schema, and compared it with `README.md`, `docs/plan.md`, and
  `docs/review.md`.
- `npm run types:check` passes; `npm run build` passes (one 934 kB chunk
  warning). `cargo test` and `cargo clippy` could not run: the crate declares
  `rust-version = "1.99"`, the machine has rustc 1.97, and there is no
  `rust-toolchain.toml`. Test claims below come from reading the suite, not
  from a fresh run.
- The review created demo data (repo `solo-review-demo`, two change requests,
  one issue, console runs, notifications). It also inserted temporary
  memberships for the review account and rebuilt `public/build` (gitignored).
  No source files were edited. See the appendix for cleanup.

## Verdict against the stated intent

Your intent: **an opinionated git forge that is also a software factory and a
CI-style job runner; the forge holds all the information; each workflow is a
factory for the codebase, and a repository can define several workflows for the
different work the team does.**

Kiln has the right vocabulary and several correct hard parts, but it does not
yet meet that intent in any of the three roles:

- **As a git forge**, it has repositories, change requests, issues, reviews,
  mirrors, and a real smart-HTTP git surface. But it is a single-owner forge
  with a team-shaped schema: there is no way to add a teammate, the browser
  editor cannot save a file, import is broken, and a direct `git push` to the
  trunk bypasses the evidence gate.
- **As a job runner**, it has triggers, jobs, steps, `needs`, schedules, typed
  inputs, live logs, and person gates. But real commands are killed at about
  60 seconds, all matching workflow files are merged into one firing, there is
  no cancel/artifact/output model, agent steps are fire-and-forget, and every
  command inherits the server environment (leaking `APP_KEY` and
  `DATABASE_URL` into logs).
- **As a software factory**, it has the right primitives (scheduled workflows,
  duty agents, change requests filed by agents), but the factory floor is not
  observable or controllable: no run belongs to a named workflow, agent work
  is not awaited, there are no artifacts or job outputs, and a duty agent can
  leave an empty change request behind.

The strongest part is the landing guarantee: a fast-forward-only compare-and-swap
onto the exact commit that passed, with the evidence cited in the history. That
is the product's spine and it is built correctly. The weakest part is that the
record can still be false (self-approval, stale approvals, fire-and-forget
agents) and the main loop cannot be completed in the browser.

### Scorecard

| Dimension | State | One-line reason |
|---|---|---|
| Git forge | Partial | Good repo/CR model; no members, no lifecycle, broken editor/import. |
| CI job runner | Partial | Good primitives; 60s cap, merged workflows, no artifacts/cancel. |
| Software factory | Early | Schedules/duty agents exist; no workflow identity, agent steps don't block. |
| Evidence / record | Promising but unsound | Landing is correct; approvals not tied to a sha, self-approval allowed. |
| Team collaboration | Not usable | Membership model exists; no invite/member UI; write = shell on host. |
| Secrets / credentials | Early | Encryption at rest is good; no job secrets, no masking, env inherited. |
| Operations | Laptop-grade | Root container, no backups/restart policy/readiness/metrics. |
| UX / visual | Half-shipped | Strong metaphor pieces; two palettes, mobile broken, a11y gaps. |

## Findings register

Severity: **P0** = stop and fix; **P1** = blocks the stated intent; **P2** =
important rough edge; **Effort** S/M/L is rough.

### P0 — The core loop and the trust boundary

| ID | Finding | Evidence | Fix | Effort |
|---|---|---|---|---|
| P0-1 | **Browser editor cannot save.** `dirty` is never set true, so Save is permanently disabled. | `resources/js/pages/ChangeRequests/Files.tsx:54,164,224,247`; live test: type text, Save stays disabled. | Set `dirty` on editor change; clear after save; add an E2E test. | S |
| P0-2 | **File tree renders blank.** Backend sends `[path,size,is_text]` tuples; the page reads objects. | Inertia payload `files:[[".kiln/workflows/ci.toml",110,true],...]`; `Files.tsx:9,159,177`; DOM buttons have no name. | Serialize as objects or read tuple indices; type the Inertia contract. | S |
| P0-3 | **No browser-only path to a repo with content.** A new bare repo has an unborn `HEAD`; opening a CR fails. Import always fails because `git clone --bare` targets the already-initialized directory. | `support/git.rs` `create_repository` then `create_change_branch`; live import of `octocat/Hello-World` → 409 "destination path already exists"; live empty-repo CR → 500. | Seed an initial commit + starter workflow; clone import to a temp dir then move; make CR creation atomic. | S/M |
| P0-4 | **Real CI jobs are killed at ~60s and console failures hang.** The framework process default is 60s; command sites set only `idle_timeout`. | `build_pipeline.rs:558/588`, `console_run.rs:30`, `agent_session.rs:333`; live `sleep 70` killed; `console_runs.id=3` stuck `running`. | Set explicit per-step timeout/forever; update the row to failed with the error on every error path. | S |
| P0-5 | **Secrets leak into logs via inherited environment.** Every `sh -c` inherits the server env; `env` in the console exposed `APP_KEY`, `DATABASE_URL`, and host API keys. | Live `console_runs.id=1`; `Process` inherits env; no sanitization at the four command sites. | Pass a fixed env allowlist (`PATH`, `HOME`, `INPUT_*`, `ENV_*`, explicit secrets). | S |
| P0-6 | **No sandbox or cross-repo isolation.** Write member / workflow / agent runs arbitrary shell as the server user; Docker has no `USER` (root). One worktree can read `.env` and other repos. | Dockerfile; `console_run.rs`; live `test -r ../../../.env` and `cat ../../repos/4.git/config` from a member's worktree. | Non-root UID + env allowlist now; per-job container/bubblewrap before untrusted writers. | M/L |
| P0-7 | **Missing worktree = 500 with an absolute path; no repair or close.** | Live `/change-requests/4/files|diff|plan` → 500 "failed to start git ... in /Users/.../storage/worktrees/4". | Treat missing worktree as a refusal; add "recreate worktree" and close/abandon. | S |
| P0-8 | **Direct `git push` to the trunk bypasses the evidence gate.** The git endpoint allows write to any branch. | `routes/git.rs`; `authorize` only checks write; no branch protection. | Reject direct trunk pushes (server hook) or make trunk read-only over git. | S/M |
| P0-9 | **"Required" agent steps are fire-and-forget.** The step succeeds when the session is queued; the firing never waits for the agent. | `build_pipeline.rs` `run_agent_step` calls `AgentSession.start()` then `mark_step(Succeeded)`; `required` only checks provider presence. | Mark running; await terminal status or verify in a later step; fail/skip accordingly. | M |
| P0-10 | **Approvals are not bound to a commit, and self-approval is allowed.** Approval before checks or before later commits still satisfies the review. | `ChangeRequestApproval` has no sha; `change_request_approvals.rs` only requires write and never checks approver != author. | Store `build_id`/`sha` on approval; invalidate on new tip; block author self-approval; optional approver count. | S/M |

### P1 — Factory / job-runner model

| ID | Finding | Evidence | Fix | Effort |
|---|---|---|---|---|
| F-1 | **All matching workflow files are merged into one firing.** There is no workflow identity on a run; manual runs execute every manual workflow; schedules create duplicate runs of all scheduled jobs. | `start_pipeline` collects jobs from every file where `workflow.fires(...)`; `workflow_runs.rs` validates one file but calls `start_pipeline`; no `workflow_id` on `builds`. | One run per workflow file/invocation; add `workflow` identity and per-workflow run records. | M/L |
| F-2 | **Duplicate job/step names collide.** Steps are addressed by `(build_id, name)`; two workflows or jobs with the same step name update the wrong row and share gate tokens. | `step_row` with `first_or_fail`; `build_steps` has no `(build_id,name)` unique index; gate token uses step name. | Namespace by workflow/job; unique constraint; parse-time duplicate rejection. | S/M |
| F-3 | **Agent jobs have no outcome, retry, or result binding.** Step success is dispatch success; agent failure is invisible to the run. | see P0-9; `AgentRun` terminal status is not linked back to `BuildStep`. | Agent run id on the step; await/fail; retries and timeout. | M |
| F-4 | **`needs` across gated/deploy jobs is broken.** Gated and deploy jobs are partitioned out of the CI graph; a job that needs one cannot run. | `run_ci_jobs` partitions; `done` excludes gated/deploy names. | Build one dependency graph including all jobs; gates suspend, they do not leave the graph. | M |
| F-5 | **Duty agents leave empty change requests.** The CR is opened before the agent works and is not closed if it produces nothing or fails. | `run_agent_step` opens CR; `file_the_work` returns Ok on empty. | Open the CR only after changes exist; close/delete empty/failed ones. | S/M |
| F-6 | **No job outputs, artifacts, caching, matrix, services, or concurrency groups.** | No models/fields/steps for outputs/artifacts; no `services`; no matrix. | Minimal artifact store + job outputs; then caching/matrix/services. | M/L |
| F-7 | **No cancel, per-job timeout, or concurrency control.** | No cancel route/process handle; only idle timeouts; single queue worker. | Cancel API + process-group kill; per-job timeout; queue concurrency. | M |
| F-8 | **Runs are not a workflow surface.** Repo lists workflows but there is no last run, schedule, enable/disable, or run history per workflow. | `Repositories/Show.tsx`; no workflow run list. | Workflow page with runs, last status, schedule, run button. | M |
| F-9 | **Build page does not name the workflow/file or group jobs.** Step names include job/step, not workflow; parallel jobs read as a flat list. | `Builds/Show.tsx`; `Build` has no workflow. | Add workflow/job grouping and links. | S/M |

### P1 — Forge / team

| ID | Finding | Evidence | Fix | Effort |
|---|---|---|---|---|
| T-1 | **No member/invite/role UI or route.** Membership is only created by tests/SQL. | `routes/web.rs`; grep `Membership` shows only read sites; no Members page. | Invite by email, list/remove, role select; audit. | M |
| T-2 | **No repository lifecycle:** rename/edit/delete/transfer/archive/leave; no command editing; no workflow creation; mirror can only be configured at creation. | `repositories.rs` only `store`/`show`; mirror tab only "Sync now". | Repo settings + lifecycle actions; mirror edit/disable/status. | M |
| T-3 | **No close/reject of a change request.** `Closed` exists in the enum but no route. | `change_request.rs`; routes only `lands`. | Close with reason; delete branch/worktree; journey event. | S/M |
| T-4 | **No instance admin; open registration.** Anyone who reaches the host can register; no user/repo admin. | `auth.rs::register`; no admin routes. | `disable_registration` flag/domain allowlist; instance admin page. | S/M |
| T-5 | **Role boundaries are inconsistent.** Issue state changes use `view`; deploy secrets use `write`; read-only UI shows write forms. | `issues.rs::update`; `environments.rs`; `ChangeRequests/Show.tsx`. | write for issue state; admin for env secrets; gate forms by `can_write`. | S |
| T-6 | **Notifications are noisy and unscoped.** Every journey event notifies every member; email is inline; no links, preferences, unread badge, or pagination. | `record_journey.rs`; `Notifications/Index.tsx`; `app_layout.tsx`. | Notify "party to" only; queue/batch email; links; badge; prefs. | M |
| T-7 | **No password change/reset or account management.** | Settings has no password section; no routes. | Change password; reset flow; email change. | M |
| T-8 | **No concurrent-editor presence/locking.** Two writers can clobber a shared worktree silently. | `change_request_files.rs` save/commit; no lock/presence. | Presence + stale-edit warning; optimistic version. | M |
| T-9 | **No review-request gesture / code owners / required approver count.** | Only a one-click approve; no request review. | "Request review" notification; code owners; count. | M |
| T-10 | **No branch protection.** Git push bypasses review/land; force-push can rewrite a passed tip. | `routes/git.rs`; no hooks. | Reject non-FF/protected-branch pushes; server hooks. | M |

### P1 — Information / evidence ("the forge holds all the information")

| ID | Finding | Evidence | Fix | Effort |
|---|---|---|---|---|
| I-1 | **The case file is fragmented.** Diff and plan are separate tabs; the plan is unlinked; agent transcripts are separate pages; history kinds are raw. | `ChangeRequests/Show.tsx`; grep `/plan` finds no link. | Case-file layout with evidence tabs; link plan/diff/transcripts; human labels. | M |
| I-2 | **The floor plan is an orphan and overclaimed.** It is reachable only by URL; it is Rust-only import-graph data, not an execution path or C4. | `code_plan.rs`; route exists; no UI link; live non-Rust repo shows two boxes. | Link it and rescope to "module map", or ship a language-agnostic file map. | S/M |
| I-3 | **Search ignores console hits and shows the wrong excerpt.** The handler returns `console_hits`; `Search.tsx` drops it; excerpts use `left(text,240)` from the start, not around the match. | `search.rs`; `Search.tsx` props. | Render console hits; use match position for excerpts; paginate. | S/M |
| I-4 | **Live status is incomplete.** Build logs stream; console and agent channels 403 because only `builds.{id}` is registered; step statuses are not pushed. | `routes/channels.rs`; live `/broadcasting/auth` 403 for console; `Builds/Show.tsx` only appends log text. | Register console/agent channels; push step status events. | S |
| I-5 | **Retention is narrower than the claim.** Only build logs/dirs are pruned; sessions, history, console output, and abandoned worktrees grow forever. | `jobs/retention.rs`; no close; README says sessions never compact. | Extend retention to worktrees/console; state session retention. | M |
| I-6 | **README/plan drift.** "48 tests" vs 92 found; "journey/history" mismatch; import/mirror/email/floor-plan claims exceed the shipped state. | `docs/plan.md`, `README.md`, live UI. | One-pass claim scrub against routes/UI. | S |
| I-7 | **No commit list or author attribution for browser commits.** Commits use `kiln <kiln@localhost>`; the CR page shows no commit history. | `worktree.rs::commit`; no commit list UI. | Pass the user identity; commit list with authors. | S/M |
| I-8 | **A false green is recordable.** Approvals stale, self-approved, agent steps unawaited, direct pushes. | P0-8/9/10. | Make the record immutable and scoped to the exact tip. | M |

### P1 — Secrets, environments, and provider/tool credentials

| ID | Finding | Evidence | Fix | Effort |
|---|---|---|---|---|
| S-1 | **CI jobs cannot use secrets/environments.** Only deploy jobs (`environment:`) receive `ENV_*`; a normal `run` job has no secret scope. | `build_pipeline.rs::job_envs` only for `job.environment`; `Environment` model. | Add job/workflow secret scopes; environments usable by any job. | M |
| S-2 | **No masking/redaction.** Secrets printed by a step are stored and searchable; agent transcripts can contain them. | `append_output` raw; `ConsoleRun.output` raw; search index. | Mask known secret values in logs, transcripts, search; deny by default. | M |
| S-3 | **Environment secrets are write-accessible, unaudited, and easy to wipe.** Any writer can edit; empty textarea wipes all; no rotation/version/audit. | `environments.rs`; `Repositories/Show.tsx`; no journey event. | Admin-only; audit; per-key edit/rotate; hide values. | M |
| S-4 | **Provider auth is per-user and partly dead.** `provider`/`base_url` are stored but ignored; only Anthropic messages are called; no repo/org/workflow provider. | `settings.rs`; `services/llm.rs`; live settings. | Honor base_url and provider; add repo-level provider + per-workflow model. | M |
| S-5 | **MCP/tool auth is missing.** MCP servers are `name url`; no headers/OAuth/token; no per-server secret. | `agent_config.rs`; `services/mcp.rs`. | Add auth headers/OAuth; store secrets encrypted; scope per server. | M |
| S-6 | **Git/mirror credentials are single and limited.** One per-repo encrypted token; no GitHub App/OAuth/SSH; no scopes/expiry; skills/plugins/import can't use private credentials. | `mirror.rs`; `install_agent_*`; `repositories.rs` import. | App/OAuth/SSH support; scoped tokens; rotation. | M/L |
| S-7 | **No job tool credentials for registries/cloud.** No package/container registry auth, no cloud OIDC, no service containers. | no models/fields; only `ENV_*`. | Registry credentials; OIDC; services. | M/L |
| S-8 | **No environment lifecycle/protection.** No promotion, per-env required reviewers, concurrency lock, rollback, or drift; deployment recorded only on success. | `deployment.rs`; deploy gate only. | Env protection rules; promotion; rollback record; concurrency. | M/L |
| S-9 | **No secret access audit or least-privilege UI.** No record of who read/rotated which secret. | no audit events; no secret UI. | Audit events; role-scoped access. | M |

### P2 — UX / accessibility

| ID | Finding | Evidence | Fix | Effort |
|---|---|---|---|---|
| U-1 | **Mobile is broken.** Fixed 224px sidebar; every page overflows at 390px. | `app_layout.tsx`; measured scrollWidth 404–749 vs 390. | Collapse sidebar under a breakpoint; responsive grids. | M |
| U-2 | **Two palettes and low contrast.** Shell/dashboard are zinc; Files/Diff/Search are warm kiln. `zinc-600` is 2.57:1. | `app.css`; page classes; computed contrast. | One warm palette; raise muted tokens to 4.5:1. | M |
| U-3 | **Accessibility gaps.** Placeholder-only inputs, no `aria-describedby`, mouse-only diff lines, hover-only plan edges, no active nav, duplicate `<main>`. | pages/components; ARIA snapshots. | Labels, focus states, keyboard paths, landmarks. | M |
| U-4 | **Dashboard still a feed + 7-field form.** Repositories are below the fold; R11 not shipped. | `Dashboard.tsx`; plan decisions 2–3. | Repos + open changes first; move creation behind a button. | S |
| U-5 | **CR page IA hides the main actions.** Worktree/diff live under "agents"; plan unlinked; Land reason only in `title`; journey wall. | `ChangeRequests/Show.tsx`. | Primary tabs; visible evidence; collapse history. | S |
| U-6 | **Files UX.** Flat list (not a tree), no delete/rename, no binary download, no unsaved guard, fetch errors silently blank. | `Files.tsx`; R10. | Tree grouping; delete/rename; binary download; error state. | M |
| U-7 | **Build page.** Duplicate cone + dial, no job grouping, no CR/repo links, no cancel, approvals without reason/role. | `Builds/Show.tsx`. | Dial only while running; group jobs; links; cancel; reason. | S/M |
| U-8 | **Settings.** Long scroll; no test connection; stored provider/model not shown; OpenAI dead; no password; no security warning for shell. | `Settings.tsx`; `settings.rs`. | Prefill; test; password; warnings; section nav. | M |
| U-9 | **Destructive actions lack confirmation.** Retire env, replace token, remove skill/plugin. | pages. | Confirm dialogs with consequences. | S |
| U-10 | **Error pages.** Long refusals are uppercased; every 409 links Settings; 500s leak absolute paths. | `Error.tsx`; live. | Human-size text; contextual links; hide internals. | S |
| U-11 | **Coal bed bug/information density.** `coal_bed.tsx:43` references a global `status`; embers show almost nothing. | source; visual. | Use `ember.status`; add labels/tooltips/legend. | S |
| U-12 | **Terminology drift.** "journey" on dashboard vs "history" in plan; "push to change/2" on a browser-first CR; README "change system" vs login "git forge". | pages/docs. | Pick one term per concept; align copy with intent. | S |

### P2 — Engineering / operations

| ID | Finding | Evidence | Fix | Effort |
|---|---|---|---|---|
| E-1 | **Non-atomic side effects.** CR row commits, then branch/worktree; landing deletes branch/worktree before marking state. Orphans/inconsistency on failure. | `open_change_request.rs`; `land_change_request.rs`. | Compensating cleanup/transaction; retryable state. | S/M |
| E-2 | **N+1 + inline mail on every event.** | `record_journey.rs`. | Batch users; queue mail; non-fatal. | S/M |
| E-3 | **Per-chunk full-row log writes on a trigram-indexed column.** | `build_pipeline.rs::append_output`; migration. | Buffer/flush; file-backed verbose logs. | M |
| E-4 | **Missing indexes.** `agent_runs.change_request_id`, `build_steps(build_id,name)`. | live schema. | Add indexes/unique constraints. | S |
| E-5 | **Hand-rolled diff parser** breaks on renames/quoted paths/hunk context. | `worktree.rs::diff`. | `-z`/`--no-renames` or a parser. | M |
| E-6 | **Path/SSRF risks.** Plugin manifest name used as a path; local-dir install copies arbitrary dirs; skill/plugin symlinks; MCP/import/mirror URLs. | `install_agent_plugin.rs`, `agent_config.rs`, `mcp.rs`, `repositories.rs`. | Validate names; block private IPs; symlink checks; allowlists. | M |
| E-7 | **Test fakes hide real bugs.** Import/mirror tests fake `git`, so both real paths are broken; no frontend/E2E/security/concurrency tests. | `tests/mirrors.rs`, `tests/repositories.rs`; no browser tests. | Real-git integration tests for import/mirror; Playwright core-loop test. | M |
| E-8 | **Docker/ops gaps.** Root, no restart policy, migrate not a dependency, hardcoded Reverb/Postgres secrets, Reverb plain HTTP, `APP_URL=localhost`, no app healthcheck. | Dockerfile/compose. | Non-root; restart; migrate gate; generated secrets; TLS docs; readiness. | M |
| E-9 | **No backup/restore/upgrade story.** `APP_KEY` loss makes encrypted secrets unrecoverable. | compose/README. | `backup.sh` + restore runbook; key-loss warning. | S |
| E-10 | **No readiness/metrics/tracing.** `/up` is liveness-only; logs-only observability; one worker. | `app.rs`, `config/services.rs`, compose. | DB probe; Prometheus metrics; worker heartbeat. | M |
| E-11 | **Toolchain drift.** Crate needs 1.99; host has 1.97; no `rust-toolchain.toml`; clippy can't run. | `Cargo.toml`; `rustc --version`. | Pin toolchain; CI parity. | S |
| E-12 | **Stale frontend assets in local serving.** Source changed after build; server served old manifest until `npm run build`. | observed; source mtime vs build. | Dev uses Vite; add a build-freshness check. | S |
| E-13 | **Dead code/migration churn.** `merge_dir`, `ExampleEvent` listener, unused props; forward-only migrations with no schema snapshot. | source; `database/schema` empty. | Remove dead code; schema dump; migration policy. | S/M |

## What works — preserve it

- **Landing is correct.** The passing firing must match the branch tip, the
  trunk must not have moved, the ref update is compare-and-swap, and the
  landing cites its firing/review runs. This is the spine.
- **The workflow parser is genuinely strict and tested.** Unknown keys,
  triggers, input types, cron, person roles, and `with` requirements fail
  loudly with the file named.
- **The step model is unified.** `run`, `kiln/agent`, and `kiln/person` share
  one job/step/record model. That is the right abstraction for a factory.
- **Secrets at rest are treated seriously.** Encrypted mirror tokens,
  environment variables, and LLM keys; SHA-256 git tokens; credential helper
  instead of argv.
- **Server-side authorization is consistently applied** on routes, API,
  search/sessions, and private build channels. A non-member gets 403.
- **The metaphor components are distinctive.** Cones, chamber, coal bed, heat
  dial, and the command palette are specific and memorable.
- **The test suite uses real git** for the core loop (seed repos, real commits,
  real landing/refusal).
- **The dogfood workflow exists** (`.kiln/workflows/ci.toml`), even if the
  local instance is not running it yet.

## Missing features and simplifications not done

| Area | Missing | Smallest viable version | Effort |
|---|---|---|---|
| Bootstrap | Seed commit + starter workflow; import into a fresh dir | On create, write README + `ci.toml`; clone to temp then move | S |
| Editor | Save, file list, delete/rename, binary download, unsaved guard | Fix contract/dirty; tree; confirm delete | S/M |
| Workflow runs | One run per workflow; workflow identity; run history | `workflow` id on runs; per-workflow run list | M |
| Job runner | Outputs, artifacts, caching, matrix, services, cancel, timeouts | Artifact store + outputs + cancel/timeout | M/L |
| Agents | Blocking steps, retries, cancel, result binding, per-step model | Await + status/retry; provider per step | M |
| Team | Members/invites/roles, review request, close/reject | Invite + role; request review; close | M |
| Repo lifecycle | Rename/edit/delete/transfer/archive/leave | Settings + transfer | M |
| Secrets | Job-scoped secrets, masking, audit, rotation | Secret model + masking + admin UI | M |
| Environments | Any job, protection rules, promotion, rollback, concurrency | Env-scoped vars + required reviewers + lock | M |
| Provider auth | Honor base_url/OpenAI; repo-level provider; per-step model | Implement one non-Anthropic path | M |
| Tool auth | MCP headers/OAuth; registry/cloud credentials; private git | MCP auth + registry secrets | M |
| Notifications | Links, badge, preferences, digest, email config | Link + badge + queued mail | S/M |
| Search | Console hits, match excerpts, pagination | Render + position + page | S |
| Ops | Backups, readiness, metrics, TLS docs, restart policy | Script + DB probe + compose fixes | S/M |
| Mobile | Read-only responsive shell | Drawer + responsive grids | M |
| Visual | One palette, contrast, labels, keyboard paths | Token migration + a11y pass | M |

## Decisions that change the plan

Recommendations are in bold. These are the choices that materially change
sequencing and scope.

| ID | Decision | Recommendation | Consequence / trade-off |
|---|---|---|---|
| D1 | **Tenancy/trust model**: single trusted team, or untrusted multi-user? | **Single trusted team behind a boundary for v1** | If untrusted, sandboxing and per-repo isolation become P0 and delay the factory work. |
| D2 | **Run model**: one run per workflow invocation, or merge matching workflows? | **One run per workflow** | Foundational refactor (workflow id, run records, run list). Required for "each workflow is a factory." |
| D3 | **Agent step semantics**: blocking or fire-and-forget? | **Blocking, with timeout/cancel and terminal status** | Builds wait on LLMs; needs timeout/abort. Required for evidence. |
| D4 | **Editor**: fix current editor or replace? | **Fix the current one** (contract, dirty, delete/rename) | S/M; unblocks the thesis cheaply. |
| D5 | **Bootstrap**: seed a commit + starter workflow? | **Yes** | First CR works; repo starts with kiln-authored README. |
| D6 | **Evidence policy**: bind approvals to sha, block self-approval, block direct trunk pushes? | **Yes to all; approver count configurable** | Some friction for solo repos; required for a trustworthy record. |
| D7 | **Team scope for v1**: members/roles/close vs solo-only? | **Members + close/reject first** | Unlocks the forge; adds a surface. |
| D8 | **Deploy secrets ownership**: write or admin? | **Admin-only** | Writers can't self-serve production; matches role model. |
| D9 | **Sandbox timing**: env allowlist now, container later? | **Env allowlist + non-root now; container before untrusted writers** | Immediate leak/RCE reduction; full isolation later. |
| D10 | **Ops bar**: laptop or team VPS? | **Team VPS: backups, readiness, restart, TLS docs** | More work before "team-ready"; prevents data loss. |
| D11 | **Visual language**: warm kiln everywhere or keep zinc? | **Warm kiln everywhere** | Full-surface restyle; one brand. |
| D12 | **Mobile**: read-only or full editing? | **Read-only responsive now** | Phone-to-production claim softened; avoids editor-on-phone work. |
| D13 | **Floor plan**: keep, rescope, or cut? | **Rescope to module map and link it** | Honest claim; language-agnostic map later. |
| D14 | **Legacy `commands`**: keep or migrate to workflows? | **Migrate and delete from the UI** | Removes two-CI confusion; one-time migration. |
| D15 | **Provider support**: Anthropic-only or OpenAI-compatible? | **Honor `base_url`; remove OpenAI until implemented** | Honest settings; less surface. |
| D16 | **Secrets model**: deploy-only env vs job/workflow secrets? | **Job/workflow secrets + environment secrets, with masking** | Required for a job runner; adds a model and UI. |
| D17 | **Provider/tool auth**: per-user only or repo/org-level? | **Per-user now; repo-level provider + MCP auth next** | Factory teams need shared credentials; avoid leaking keys to jobs. |
| D18 | **Secret manager**: built-in vs external? | **Built-in encrypted DB for v1; external later** | Simpler now; APP_KEY loss is critical. |
| D19 | **Environment protection**: reviewers/locks/rollback? | **Production: required reviewer + concurrency lock + rollback record** | Safer deploys; more UI. |

## Proposed plan and work items

Sequencing assumes one engineer. Calendar is not a commitment; the order is.

### Phase 0 — Make the core loop real (1–2 weeks)

1. **Editor contract + save.** Serialize `worktree_files` as objects (or fix
   the page); set dirty on change; add delete/rename; add a Playwright test
   that types, saves, commits, and sees a firing.
2. **Bootstrap.** Seed README + starter `ci.toml` on create; fix import
   (clone to temp, then move); make CR creation atomic with cleanup; add
   close/abandon.
3. **Process safety.** Env allowlist for every `sh -c`; explicit command
   timeout/forever; update console/agent rows on error; non-root Docker user.
4. **Authorization fixes.** Issue state requires write; read-only UI hides
   write forms; environment secrets require admin; fix channel auth for
   console/agent.
5. **Evidence integrity.** Approval stores `build_id`/sha; no self-approval;
   new tip invalidates approval; reject direct trunk pushes.
6. **Minimal team.** Invite by email + role list/remove; close/reject CR.

### Phase 1 — Make it a factory (2–4 weeks)

1. **Workflow identity and isolation.** One run per workflow; `workflow` on
   runs; per-workflow run list/last run/schedule; manual run selects exactly
   one; schedules one run per workflow; unique job/step identity.
2. **Agent jobs as first-class steps.** Await terminal status; retries,
   timeout, cancel; result on the step; required semantics; per-step model.
3. **Dependency graph.** Gates suspend inside the graph; deploy jobs participate
   in `needs`; parse-time cycle/missing-name validation.
4. **Runner capabilities.** Job outputs/artifacts; cancel; per-job timeout;
   concurrency groups; minimal caching; service containers.
5. **Duty agents.** Open the CR after work exists; close empty/failed ones;
   link the run.
6. **Secrets and environments.** Job/workflow secret scopes; `ENV_*` for any
   job; masking/redaction; admin audit; environment protection rules.
7. **Run page.** Timeline of jobs/steps/agents/gates; workflow name; logs;
   links to the CR/commit.
8. **Observability.** Live step status events; readiness probe; queue/build
   metrics.

### Phase 2 — Make it a forge (2–4 weeks)

1. **Repo lifecycle.** Rename/edit/delete/transfer/archive/leave; command and
   workflow editing; mirror edit/disable/status.
2. **Review flow.** Request review, code owners, approver count, close/reject,
   commit list with authors.
3. **Notifications.** Party-to scoping; links; unread badge; per-event prefs;
   queued email; SMTP config.
4. **Search.** Console hits; match-centered excerpts; pagination; filters.
5. **Import/mirror.** Public/private import with credential; App/OAuth/SSH;
   branch protection; non-FF rules.
6. **Account.** Password change/reset; registration control; instance admin.

### Phase 3 — Operate it (1–2 weeks)

1. Backups/restore/upgrade runbook; APP_KEY loss warning.
2. Compose: restart policy, migrate dependency, generated secrets, TLS
   reverse-proxy sample, resource limits.
3. Metrics/tracing; queue depth; build duration; worker heartbeat.
4. Retention for worktrees/console/sessions; abandoned CR cleanup.
5. Quotas/rate limits; audit log.

### Phase 4 — Polish and differentiate (ongoing)

1. One warm palette; contrast; labels/keyboard/focus; duplicate `<main>`.
2. Mobile read-only shell.
3. Floor plan rescope + link; case-file layout.
4. Onboarding demo repo; empty states; error pages.
5. Terminology pass ("workflow/run/job/check/history") and README scrub.

## First sprint acceptance criteria

A new user can, with no terminal:

1. Register, create a repository, and receive a seeded README + starter
   workflow.
2. Open a change request; see a named file tree; edit a file; save; commit.
3. See checks start, stream live, pass or fail with the failing output.
4. See the run page name the workflow and its jobs; see the change request
   cite the firing.
5. Land only when the latest firing at the tip passed; the trunk fast-forwards
   to that exact commit.
6. A 90-second command completes; a failing command shows failed, with output.
7. Console output does not contain `APP_KEY` or `DATABASE_URL`.
8. A read-only member cannot change issue state or submit write forms.
9. An author cannot approve their own change; a new commit invalidates an old
   approval.
10. The repository/change/build pages are readable at 390px without horizontal
    scrolling.

## Appendix

- Raw reports: `docs/reviews/2026-12-11/raw/`.
- Environment changes: started `kiln`, `queue:work`, `reverb:start`; created
  `coach@kiln.test` / `password123`; inserted temporary memberships; demo data
  in repo `solo-review-demo`, CRs #4/#5, issue #3, console runs, builds #11/#12,
  notifications. Rebuilt `public/build` (gitignored). No source edits.
- Limitations: no real LLM dispatch (no provider key), no real mirror push, no
  fresh `cargo test`/`clippy` (toolchain), no external SMTP.
- Cleanup: delete repo `solo-review-demo` and review memberships/data if you do
  not want the demo state; the review account can be deleted.
