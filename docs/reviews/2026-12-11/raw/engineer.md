# Kiln — Code & Architecture Review (Staff Engineer)

## One-paragraph verdict

Kiln is a genuinely coherent first cut: the core loop — change request → worktree → commit → firing → evidence → landing — is implemented end-to-end and protected by per-route authorization checks that are almost always right. It is built for a technical owner who wants browser-first, evidence-before-landing development on their own laptop or VPS, and for that user the happy path works. It is not ready for anything adversarial or multi-tenant. The two properties that most threaten the product thesis are (1) a "required" agent step never actually waits for the agent's outcome, so a required review can silently pass while the agent is still running or has already failed, and (2) every agent in the system can run arbitrary `sh -c` commands as the server user with no sandbox, which combined with prompt-injection-via-repository-content is a full remote code execution path. Below that sit a pile of rough edges: synchronous per-recipient emails on the hot path, per-chunk full-row log rewrites on a trigram-indexed column, un-indexed hot lookups, a fragile hand-rolled git diff parser, a stored-but-ignored `base_url`, and several non-atomic filesystem/D B operations that leave orphaned rows under partial failure. The framework fit (Laravel for Rust + Inertia) is used idiomatically and is not the problem; the problems are all ordinary product-engineering omissions.

> Static checks: `npm run types:check` passes. `cargo clippy --all-targets` could not run: the crate declares `rust-version = "1.99"` and the framework requires rustc 1.99, but the machine has 1.97 (`RUSTUP_TOOLCHAIN` override). Not a code smell by itself, but it means the declared minimum toolchain is untestable here.

## Top findings

### 1. Agent tools can escape the working directory and run arbitrary commands — HIGH
- **Evidence (observed):** `src/workflows/agent_session.rs:321-327` (`tool_read_file`) rejects only `..`, then does `tokio::fs::read_to_string(format!("{dir}/{path}"))`. An absolute path such as `/etc/passwd` does not contain `..` and is read verbatim; a symlink inside the worktree pointing out of it is followed. `tool_run_command` (`:332-334`) runs `Process::new(["sh","-c", command])` with no sandbox, no path jail, and only a 2-minute idle timeout; the build console (`src/http/handlers/change_request_files.rs:113-130` → `src/jobs/console_run.rs:36-40`) does the same for any user with write access. These are presented as "the same trust the workflow steps carry."
- **User impact:** anyone who can write to a repository — or who can put content the agent will read (a README, an issue body) — can get a shell as the web/queue user. This is the classic "repo content is a prompt injection" path made concrete: the agent's `run_command` tool turns injected instructions into real commands. In the self-hosted single-owner case this is a footgun; with any collaborator or any public import it is RCE.
- **Recommendation (smallest fix):** reuse `jail()` for `read_file` and `list_files`, and run agent `run_command` in the same jailed build dir with no absolute-path handling; drop `run_command` from the default enabled tools (`src/support/agent_config.rs:8` enables all four by default). Do not expose `sh -c` to the LLM at all until there is a container/filesystem sandbox. Re-scope the console command to the worktree with the existing `jail` guard and a per-command allowlist or explicit confirmation.
- **Effort:** M (tool redesign + default-off + sandboxing is a separate L).

### 2. "Required" agent steps are fire-and-forget: the build never waits for the agent — HIGH
- **Evidence (observed):** `src/workflows/build_pipeline.rs:495-528`: `run_agent_step` creates the `AgentRun`, calls `AgentSession{..}.start()` (enqueues the workflow) and immediately `self.mark_step(name, StepStatus::Succeeded, ...)`. The `required` flag only affects the *pre-dispatch* provider check (`:470-484`); once a provider exists, the step succeeds the moment the session is queued. Nothing links the agent run's final status back to the firing.
- **User impact:** the central promise in the brief — "a TOML workflow decides ... what a person must approve," "evidence before landing" — is silently weaker than the TOML reads. A required review step turns green, the firing passes, and the change can land while the agent is mid-run or after it failed. This is the single worst correctness gap for the product thesis.
- **Recommendation:** make `run_agent_step` await the session result (or record the run id and let a later step verify `AgentStatus::Succeeded`), and fail/skip the firing accordingly. At minimum, mark the step "running", not "succeeded", and gate the firing's success on the run's terminal status.
- **Effort:** M.

### 3. Issue state changes are authorized with `view`, not `write` — HIGH
- **Evidence (observed):** `src/http/handlers/issues.rs:71-77`: `update` (PUT `/issues/{issue}`) calls `authorize(user, &issue)` which at `:90-93` is `RepositoryPolicy::view`. Compare `issues::store` (`:38`) and `issue_comments::store` (`:20`), which correctly use `write`.
- **User impact:** any collaborator with read access can close or reopen issues. It is an integrity hole, not a read hole, but it is a clear authorization regression against the rest of the codebase.
- **Recommendation:** use `RepositoryPolicy::write` in `update`. One-line change plus a regression test asserting a read-only member gets 403/redirect-refused.
- **Effort:** S.

### 4. Every journey event does N+1 queries and sends email inline on the request path — HIGH
- **Evidence (observed):** `src/actions/record_journey.rs:36-49` (`participants`) loads the owner plus all members, then issues `User::find` per member; `notify_participants` (`:63-72`) creates one `Notification` and sends one `mail::to(...).send(...)` per participant, synchronously, inside every `record_journey` call. `record_journey` is called on commit, landing, rebase, comments, console commands, agent dispatch — i.e. the hot path.
- **User impact:** every comment or commit fans out to 1 DB lookup + 1 insert + 1 SMTP round-trip per collaborator, inline. A repo with a dozen members becomes unusably slow, and one slow SMTP server blocks the web request (and the queue worker) indefinitely. It is also a notification flood with no batching or per-user opt-out.
- **Recommendation:** batch-load members in one query (`is_in`), and move email into a queued job that reads the already-created `Notification` rows. Short term, wrap the SMTP send in a timeout and treat failures as non-fatal.
- **Effort:** S–M.

### 5. Build logs rewrite the whole row per output chunk on a trigram-indexed column — HIGH
- **Evidence (observed):** `src/workflows/build_pipeline.rs:658-668` (`append_output`): for every streamed chunk it reads the full `BuildStep`, appends, and `update!`s the whole `output` long_text. `output` carries a GIN trigram index (`database/migrations/2026_12_09_140000_add_search_to_logs.rs`), so each chunk triggers a full-row rewrite plus a GIN index update. Verbose builds (the beta feature) keep every line, making this worse exactly when it is enabled.
- **User impact:** a single long build is a steady stream of index churn; several concurrent builds will saturate Postgres and the queue worker. This will be the first thing to fall over under real load.
- **Recommendation:** buffer log lines and flush to the row on an interval (or at step end); keep the trigram index only on the final output. For verbose logs, append to a file on disk and store the path, not the whole text.
- **Effort:** M.

### 6. `open_change_request` is non-atomic: orphaned rows on partial failure — MEDIUM
- **Evidence (observed):** `src/actions/open_change_request.rs:18-31` commits the `ChangeRequest` row inside a transaction, then calls `create_change_branch` and `attach_worktree` *outside* it (`:42-43`). If either fails (stale `change/{number}` branch from a previous crash, disk error), the row exists with no branch and no worktree, and the user sees a broken request. There is no compensation path.
- **User impact:** unrecoverable half-created change requests after any transient failure; the user must manually delete them (no UI for that).
- **Recommendation:** either create the branch/worktree first and only insert the row once they succeed, or record the failure and offer cleanup. Wrap the whole thing in a compensating step that deletes the row on error.
- **Effort:** S.

### 7. `base_url` (and the openai provider choice) is stored but ignored — MEDIUM
- **Evidence (observed):** `src/http/handlers/settings.rs:52-60` accepts `provider` (anthropic/openai) and `base_url` and stores them on the user; `src/services/llm.rs:45` hardcodes `https://api.anthropic.com/v1/messages` and `resolve` (`:17-29`) never reads `base_url` and maps every provider to the Anthropic messages API.
- **User impact:** self-hosters who point the provider at a proxy, a local model server, or OpenAI get requests silently sent to Anthropic with the wrong key, or see the feature simply not work. It is dead UI — a setting that lies.
- **Recommendation:** either honor `base_url` (and remove the openai choice until there is an OpenAI path), or delete the `base_url` field. The cheapest correct option is to route `base_url` through `client::post` and document that only Anthropic-compatible APIs are supported.
- **Effort:** S.

### 8. Person-gate tokens key off the *step name*, so duplicate step names collide — MEDIUM
- **Evidence (observed):** `BuildPipeline` addresses steps by name everywhere: `step_row` filters on `(build_id, name)` with `first_or_fail` (`src/workflows/build_pipeline.rs:692-696`); the person-gate token is `builds.{build_id}.person.{step.name}` (`:296-300`). The `build_steps` table has no `(build_id, name)` index (confirmed live: only `build_steps_build_id_id_index`), and nothing prevents two jobs declaring a step named `test`. `open_person_gate` stores the step name in `DeployApproval.job`; the approval handler reconstructs the same token (`src/http/handlers/build_deploy_approvals.rs:95-99`), so a name collision in one build means the wrong gate resumes and/or `first_or_fail` fails.
- **User impact:** valid workflows that happen to share a step label (very easy across jobs) produce wrong logs and stuck gates. Inferred failure mode, but the missing uniqueness/index makes it certain to bite.
- **Recommendation:** scope step identity by job (and/or index), and add a unique `(build_id, name)` index. At minimum, reject duplicate step names at `into_job_plans` time.
- **Effort:** S–M.

### 9. `next_issue_number` races across concurrent agents — MEDIUM
- **Evidence (observed):** `src/workflows/agent_session.rs:542-550` computes `number = max + 1` outside a transaction; `tool_file_issue` (`:355-382`) calls it per filing. `issues` has `unique(["repository_id","number"])` (`database/migrations/2026_12_03_000000_create_forge_tables.rs`). Two agents filing simultaneously on one repo can compute the same number; one insert fails and that tool call returns an error. The `issues::store` handler does it correctly in a transaction, so the race is specific to the agent path.
- **User impact:** intermittent "couldn't file the issue" from agents under any concurrency. Self-healing only if the agent retries.
- **Recommendation:** allocate the number inside the insert transaction, or rely on a sequence / unique-constraint retry.
- **Effort:** S.

### 10. Plugin manifest `name` is used as a filesystem path without sanitization — MEDIUM
- **Evidence (observed):** `src/actions/install_agent_plugin.rs:71-81`: `manifest.name` (attacker-controlled content of a cloned repo) becomes `final_dir = plugin.dir(user.id)` where `AgentPlugin::dir` (`src/support/agent_config.rs:145-151`) is `storage/app/agent-plugins/{user_id}/{name}` with no character check (the earlier `dir_name` check at `install_agent_plugin.rs:22` only validates the *source-derived* name, not the manifest name).
- **User impact:** installing a plugin whose manifest declares `name = "../../x"` (or an absolute path) can escape the per-user plugins directory. It is an admin-triggered local path traversal, not remote, but it is a real boundary that should not trust repo content.
- **Recommendation:** validate `manifest.name` with the same alphanumeric/`-`/`_` rule before using it as a path component.
- **Effort:** S.

### 11. Hand-rolled `git diff` parser breaks on quoted/renamed paths and hunk headers — LOW/MEDIUM
- **Evidence (observed):** `src/support/worktree.rs:91-131`: `diff()` splits paths with `rsplit(" b/")` and parses hunk line numbers by `split('+').nth(1).split(',')`. A filename containing " b/", or a rename line (`rename from`/`rename to`), or a hunk header carrying a function context after `@@` all parse wrong; diff-comment anchors (`DiffLine.number`) then attach to the wrong line.
- **User impact:** diff comments and the case file mis-anchor on any non-trivial diff (renames, paths with spaces/`b/`). It silently corrupts the evidence the landing cites.
- **Recommendation:** use `git diff --no-ext-diff -z --no-renames` (or `--raw` for the file list) and parse NUL-delimited records, or shell out to `git diff --word-diff`/a small parser crate. Do not parse the default porcelain by string slicing.
- **Effort:** M.

### 12. Missing indexes on hot lookups + N+1 in `due_workflows` — LOW/MEDIUM
- **Evidence (observed):** `agent_runs.change_request_id` has no index (confirmed live via `\d agent_runs`); `change_requests::show` filters `AgentRun::change_request_id` on every view (`src/http/handlers/change_requests.rs:91-95`). `build_steps` has no `(build_id, name)` index (see #8). `fire_due_workflows` (`src/jobs/due_workflows.rs:9-31`) runs per minute, walks every repository, and forks several git processes per repo (default branch, `ls-tree`, `show` per workflow file) inside one loop with no parallelism; `workflow_files` (`src/support/git.rs:186-214`) spawns one `git show` per `.toml` file.
- **User impact:** page loads and the minute tick degrade as repository count grows; with many repos the scheduler tick can overlap itself.
- **Recommendation:** add the two indexes; batch/limit the scheduler's git work (or shard by repo across ticks).
- **Effort:** S.

## What works well

- **Consistent per-route authorization.** Nearly every handler begins with `authorize(RepositoryPolicy::*, ...)` and the policy (`src/models/repository.rs:32-48`) correctly layers owner/admin/write/view over memberships. The one miss is finding #3, which stands out because it is so thorough elsewhere.
- **Landing is actually correct.** The compare-and-swap via `git update-ref <old> <new>` (`src/support/git.rs:164-173`) plus the ancestor check and the "latest passing firing must match the tip" rule (`src/actions/land_change_request.rs:14-63`) is a sound fast-forward-only landing with real evidence gating. This is the hard part of the product and it is done right.
- **Secret handling is disciplined.** Git tokens are stored only as SHA-256 (`src/support/git_token.rs`), mirror tokens and environment variables are encrypted at rest (`Encrypted`), and the mirror push passes the token through a credential helper's environment rather than argv (`src/workflows/sync_mirror.rs:26-45`). LLM keys are encrypted too.
- **Strict, tested workflow parsing.** `definition::parse` validates triggers, input types, defaults, choices, and person-step roles (`src/workflows/definition.rs`), and the tests in `tests/workflows.rs` cover the error cases well.
- **The test suite exercises real git.** `tests/common/mod.rs` seeds bare repos and pushes real commits; `tests/change_requests.rs` tests actual landing, the stale-trunk refusal, and branch deletion. These are integration tests, not mocks, and they cover the core loop.

## Missing features / simplifications not done

| Feature | Why it matters | Smallest viable version | Effort |
|---|---|---|---|
| Agent completion gate on firings | required steps don't block (finding #2) | await/verify `AgentStatus::Succeeded` before the step succeeds | M |
| Agent sandboxing | RCE via `run_command` + prompt injection (finding #1) | jail tools + default-off `run_command` | M |
| Force-push / branch protection | a push can rewrite a passed branch tip; `receive.denyCurrentBranch` is set but nothing blocks non-FF or protects trunk | reject non-fast-forward pushes to `main` and to branches with a passing firing | M |
| Build cancellation + timeouts everywhere | no way to stop a stuck firing; `fetch_source`/mirror have timeouts but `http-backend` and MCP do not | add cancel to `RunningProcess` and timeouts to MCP/git bridge | S–M |
| Diff fidelity | naive parser corrupts anchors (finding #11) | `-z`/`--no-renames` machine parsing | M |
| Notification controls | per-event email with no opt-out | per-repo or per-user notification toggle; queue email | S |
| `base_url`/openai path | stored setting is dead (finding #7) | honor `base_url` or remove the field | S |
| Rollback for partial failures | orphaned rows/worktrees (finding #6) | compensating delete on failure | S |

## Code or feature smells

- **God job vs. thin workflow split.** `build_pipeline.rs` (787 lines) is doing pipeline orchestration, process streaming, step bookkeeping, gate state, and deployment recording in one impl; the "workflow" abstraction (`Run`/`step`) is used for suspend/resume but the domain logic is not decomposed. `agent_session.rs` mixes the LLM loop, tool execution, MCP plumbing, and filing in one place. Not a rewrite candidate, but future features (retries, more step kinds) will keep piling on.
- **Stringly-typed statuses.** `BuildStatus`, `StepStatus`, `AgentStatus`, `ConsoleRun.status` (`"running"/"succeeded"/"failed"`), `DeployApproval.decision` (`"pending"/"approved"/"rejected:<reason>"`), and journey `kind` are all free strings. The `rejected:<reason>` encoding is parsed nowhere on the pipeline side (the pipeline only sees the bare `"rejected"` resume value), so the recorded reason and the runtime behavior have already drifted.
- **Per-chunk DB writes as a streaming mechanism.** The log "streaming" is really a broadcast + full-row upsert per chunk; the durable source of truth is a hot-updated text column (finding #5). This is a smell of premature Inertia-live-prop plumbing over a real log store.
- **`clone_url` vs. actual git route.** `src/http/handlers/repositories.rs:152` builds `{app.url}/git/{repository.id}`; the actual route is `/git/{repository}/{*path}` with `http-backend` expecting `{id}.git/...` in `PATH_INFO` (`src/http/handlers/git.rs:93`). The displayed URL and the working URL are different shapes; the page's copy box likely shows the wrong one.
- **Dead/ignored data.** `llm_base_url` and the openai provider (finding #7); `merge_dir` is exported but unused in the landing flow (landing fast-forwards, never merges) — a leftover from an earlier design. `Rebase`/`merge_dir` is dead weight until non-FF landing exists.
- **Migration churn.** `pull_requests` renamed to `change_requests`, `social_login` columns dropped, `issue_comments` gained a nullable `change_request_id`, all within a week (`database/migrations/2026_12_03_*`). There is no consolidated schema, so a fresh install replays the whole arc; `database/schema/` is empty despite `.with_schema(...)` being configured. That is a maintenance hazard for the "maintain this in a year" question.

## Questions / decisions for the owner

1. **Is arbitrary agent `run_command` acceptable for your deployment model?** Recommendation: no — default it off and require an explicit per-user opt-in until a sandbox exists. Trade-off: agents lose the ability to run tests/fix builds, which is a big part of the demo, but the current version is RCE-adjacent the moment any collaborator or import is involved.
2. **Should a "required" agent step block the firing?** Recommendation: yes, wait for the run's terminal status. Trade-off: builds become as slow as the LLM, and you need a timeout/abort path — which the product needs anyway.
3. **Is fast-forward-only landing the long-term design, or do you intend real merges?** Recommendation: keep FF-only and delete `merge_dir`/merge scaffolding. Trade-off: rebases become mandatory whenever trunk moves; that is simpler and safer and matches the evidence story.
4. **Do you want notifications to email everyone by default?** Recommendation: yes but queued, batched, and with per-repo opt-out. Trade-off: a little product work now vs. a mail-flood complaint the first week a repo has three collaborators.
5. **Keep or remove the `base_url`/openai settings?** Recommendation: keep only what is implemented — honor `base_url` for Anthropic-compatible endpoints and drop the openai option until an OpenAI path exists. Trade-off: honest but smaller surface vs. a setting that lies.
6. **Is the per-minute scheduler tick okay as-is?** Recommendation: yes for now, but add the `change_request_id` and `(build_id, name)` indexes first, and revisit the per-repo git fork loop once you have more than ~20 repositories. Trade-off: none for the indexes; the scheduler refactor can wait.

*Inference is marked where used; everything else is observed from the source, the live schema, or the running app (verified `/api/version`, `/up`, and index listings via `kiln-postgres`).*
