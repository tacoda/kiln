# Platform / Infrastructure review — Kiln

**Role:** Platform/infrastructure engineer — self-hosting and operations.
**Date:** 2026-12-11 · **Scope:** Dockerfile, docker-compose.yml, .env.example,
Cargo.toml, src/app.rs, src/config/, jobs/, console/, support/, services/,
routes/git.rs, retention/queue/scheduler, plus live tests against the running
instance and read-only Postgres.

## One-paragraph verdict

Kiln is a genuinely coherent single-binary product — a web server, a database
queue worker, a scheduler, and a Reverb WebSocket server wired together in one
compose file, with secrets encrypted at rest and the data partitioned across two
named volumes. As a single-tenant tool for one trusted person on their own
laptop it is close to workable. As a self-hosted service for a team it is not:
every workflow `run` step, console command, and agent `run_command` executes
arbitrary shell as the server's own user (root in Docker) with the server's
**entire environment inherited**, which I proved live leaks the Postgres
password and the master encryption key (`APP_KEY`) into build logs readable by
any repo viewer. There is no sandbox, no resource limit, no filesystem
isolation between repositories, no member-management UI, no backup story, and
CI/console commands are silently capped at ~60 seconds with failures left stuck
on "running" in the UI. The core idea is sound; the operational surface is a
set of sharp edges a team deployment would hit in the first week.

## Top findings

**1. Secrets leak into logs through the inherited process environment — blocker**
- Evidence (observed, live): I opened change request #6 on `kiln-demo` and ran
  `env` in the Files-tab console. `console_runs.id=1` output contains
  `DATABASE_URL=postgres://postgres:kiln@…/kiln`, `APP_KEY=base64:…` (the key
  that decrypts every mirror token, environment secret, and LLM key), plus the
  ambient host's `OPENAI_API_KEY`, `GITHUB_TOKEN`, `JIRA_API_TOKEN`. Root cause:
  `Process` "inherit[s] its environment" (laravel-rust `process.rs` module doc),
  and every command path runs `sh -c` with that env — `src/jobs/console_run.rs:30`,
  `src/workflows/build_pipeline.rs:558` and `:588`, `src/workflows/agent_session.rs:333`.
  None calls `.envs()` to sanitize.
- User impact: any user with write access to one repo (or a prompt-injected agent
  whose default `run_command` tool is on) can dump the DB password and the master
  key, then decrypt every secret in the database. A read-only member can read the
  same output afterwards. This defeats all the at-rest encryption in the product.
- Recommendation: sanitize the child environment to a fixed allowlist (PATH,
  HOME, `INPUT_*`, `ENV_*`, per-build values) before every `sh -c`; never inherit
  `DATABASE_URL`/`APP_KEY`/provider keys. Effort: S.

**2. Arbitrary code execution, un-sandboxed, as root — blocker**
- Evidence (observed): `Dockerfile` final stage is `debian:bookworm-slim` with no
  `USER` directive; `ENTRYPOINT ["/app/kiln"]` runs as root. The `sh -c` sites in
  finding 1 run with the server's privileges; no chroot, cgroup, network policy,
  or seccomp anywhere. `runner_limit` (4, or 8 with the `beta_runners` lottery
  flag, `src/features.rs`) limits only concurrent commands per build, not memory,
  CPU, disk, or process count. `src/support/agent_config.rs` enables `run_command`
  by default for every user.
- User impact: one compromised agent prompt or one hostile repo-writer = full
  control of the container, every repository, and (via `killpg`-style process
  groups only) whatever the container user can touch. On a VPS with a mounted
  Docker socket or privileged flags this escalates to the host.
- Recommendation: run builds/agents/console in a dedicated non-root UID with
  `docker compose` resource limits as the immediate fix; a per-job container
  (or at least `bubblewrap`/gVisor) as the real one. Effort: M (L for full sandbox).

**3. No cross-repository isolation (multi-tenancy absent) — high**
- Evidence (observed + inference): all repos/worktrees/builds live under one
  `storage/` owned by one OS user (`src/support/git.rs`: `repos/{id}.git`,
  `worktrees/{id}`, `builds/{id}`). A workflow `run = "cat ../worktrees/5/…"` or
  `find /app/storage …` reads another repo's data. There is no member-management
  route or handler anywhere in `src/routes/web.rs` or `src/http/handlers/`
  (grep for `Membership` shows only read sites in dashboard/search/api/agent_runs);
  the `memberships` table is seeded but nothing adds to it. Registration is open
  (`src/http/handlers/auth.rs::register`), no invite or approval gate.
- User impact: "run it for a team" is not reachable — you cannot add a teammate
  through the app, and any account that can write one repo can read everything.
- Recommendation: decide the tenancy model first (see decisions); at minimum add
  a member-management surface and per-repo filesystem UID/ownership. Effort: L.

**4. CI / console / agent commands are capped at ~60 seconds, and failures hang — high**
- Evidence (observed): `Process` default total timeout is 60s
  (`laravel-rust-schedule …/process/mod.rs:32` `DEFAULT_TIMEOUT`, enforced in
  `process/driver.rs:41` `deadline`). Every command site sets only
  `.idle_timeout(15.minutes())` or `.idle_timeout(2.minutes())` and never
  `.timeout()`/`.forever()` (`build_pipeline.rs:560,590`, `console_run.rs:32`,
  `agent_session.rs:335`). Live test: console `sleep 70` was killed — `failed_jobs`
  row records "the job ran longer than its timeout of 1m" (the queue job's own
  1-minute default), and `console_runs.id=3` is left permanently `running` with
  empty output, no error surfaced to the UI.
- User impact: real CI (`cargo test`, `npm run build`) that exceeds a minute
  fails, and the user sees an infinite spinner with no reason. This is the most
  likely first "it's broken" moment for a real repository.
- Recommendation: set explicit per-step `.timeout()` (or `.forever()`), and make
  `ConsoleRunJob`'s `handle` update the row to `failed` with the error on any
  error path, not only on success. Effort: S.

**5. Docker/compose operations: startup race, no restart policy, hardcoded secrets, root — high**
- Evidence (observed in `docker-compose.yml`): `app`/`worker`/`scheduler`/`reverb`
  depend only on `postgres: service_healthy`; the `migrate` service (`migrate
  --force`, `restart: 'no'`) is not a dependency, so on first boot the app and
  worker start before tables exist. No `restart` policy on any service, so a
  Postgres blip kills the worker permanently. `REVERB_APP_KEY: kiln-app-key`,
  `REVERB_APP_SECRET: kiln-app-secret`, and `DATABASE_URL`'s `postgres:kiln`
  password are hardcoded and identical across installs. Reverb is published on
  plain HTTP `8080:8080`. No healthcheck on `app`/`reverb`; `/up`
  (`src/app.rs:…health("/up")`) is liveness-only (does not probe DB/queue).
- User impact: a team's first `docker compose up` can 500 for the first minute;
  any crash after that is permanent until hand intervention; every install shares
  the same WebSocket/DATABASE credentials.
- Recommendation: make `app`/`worker`/`scheduler`/`reverb` depend on `migrate`
  with `service_completed_successfully`, add `restart: unless-stopped`, generate
  Reverb secrets and a Postgres password at install time, and document TLS
  termination. Effort: S/M.

**6. Live console and agent-session streaming is dead code — medium**
- Evidence (observed in code): `src/routes/channels.rs` registers only
  `builds.{build}`. The frontend subscribes to `console.{id}`
  (`resources/js/pages/ChangeRequests/Files.tsx`) and `agent-runs.{id}`
  (`AgentRuns/Show.tsx`), but the framework's broadcast auth "denies a channel
  that no handler's pattern matches with a `403`"
  (`laravel-rust-http …/broadcast/channels.rs`). The server broadcasts to both in
  `console_run.rs` and `agent_session.rs::record`.
- User impact: console output and agent transcripts do not stream live; they only
  appear after a reload. The "logs stream live" claim in the README is only true
  for build logs.
- Recommendation: add `channel.private("console.{id}", …)` and
  `channel.private("agent-runs.{id}", …)` with view authorization, mirroring
  `builds.{build}`. Effort: S.

**7. No backup/restore or upgrade story; losing APP_KEY is unrecoverable — medium**
- Evidence (observed): the only operational artifact is the two compose volumes
  plus `APP_KEY`. `Mirror.token`, `Environment.variables`, and `User.llm_api_key`
  are `Encrypted<String>` under `APP_KEY` (`src/models/*.rs`); nothing in the repo
  documents dumping/restoring Postgres, backing up `kiln-storage`, or rotating the
  key. README's only upgrade note is "named volumes… keep your data." No migration
  down-path (forward-only, `build.rs` pins migrations into the binary).
- User impact: a lost key means every mirror token, environment secret, and LLM
  key is permanently undecryptable; a botched upgrade has no documented rollback.
- Recommendation: ship a `backup.sh` (pg_dump + tar of storage + APP_KEY into a
  secret store) and a restore runbook; state the key-loss consequence in the docs.
  Effort: S.

**8. Server-side fetch of arbitrary URLs (import / mirror / MCP / plugin) — medium**
- Evidence (observed): repo import runs `git clone --bare <url>` with only
  `\Ahttps?://\S+\z` validation (`src/http/handlers/repositories.rs::store`), a
  10-minute timeout, and no size cap. Agent plugins/skills `git clone --depth 1
  <source>` any `http(s)`/`git@` URL (`src/actions/install_agent_*.rs`). MCP
  servers are arbitrary user URLs (`src/services/mcp.rs`).
- User impact: a registered user can make the server fetch
  `http://169.254.169.254/…` or internal addresses (SSRF) and pull the result
  into a repo they can then read; oversized clones exhaust disk.
- Recommendation: block private/loopback/link-local addresses for import and
  plugin URLs, cap clone size, and add an allowlist toggle. Effort: M.

**9. Observability is logs-only; health is liveness-only — medium**
- Evidence (observed): `src/config/services.rs` exposes only `SENTRY_DSN`;
  `.env.example`'s OTLP trace lines are commented. No metrics endpoint, no queue
  depth/duration, no build-concurrency gauge, no structured request logging.
  `/up` returns 200 without touching the database.
- User impact: when the queue worker wedges or builds pile up, an operator has no
  signal until users complain; the "healthy" endpoint can be green while Postgres
  is down.
- Recommendation: add a readiness probe that checks the DB, and a minimal
  Prometheus metrics endpoint (queue depth, build count/duration, worker
  heartbeat). Effort: M.

**10. Unbounded growth and orphaned worktrees — low/medium**
- Evidence (observed): `prune_old_builds` (`src/jobs/retention.rs`) only clears
  `build_steps.output` and `builds/{id}` dirs for builds beyond the last 100;
  sessions, journey events, console runs, and diff comments are never compacted
  (README confirms "sessions and history never compact"). There is no
  close/abandon flow for a change request — only `land` — so an abandoned change
  request keeps its worktree and branch forever (`remove_worktree` is only called
  from `land_change_request.rs:97`).
- User impact: long-lived instances grow without bound; a team that opens and
  abandons many requests leaks disk and branch refs.
- Recommendation: add a "close/abandon" action that removes the worktree and
  branch, and extend retention to worktrees and old console output. Effort: M.

**11. CORS and TLS posture — low**
- Evidence (observed): `src/config/cors.rs` sets `origins: Allowed::Any` for
  `api/*` with `credentials: false`; the API authenticates with a bearer git
  token (`src/http/handlers/api.rs::api_user`), so `Any` is acceptable today but
  is a tripwire. Compose serves plain HTTP; `SESSION_ENCRYPT=false` and no
  `secure` cookie config, so a reverse-proxy HTTPS deployment is assumed but
  never documented.
- User impact: low today; a future cookie-authenticated API or a missed proxy
  config would turn `Any` into a CSRF/credential risk.
- Recommendation: document the TLS/reverse-proxy path, set secure cookie flags
  when `APP_URL` is https, and narrow CORS to the app origin. Effort: S.

## What works well

- **Secrets at rest are treated seriously.** Mirror tokens, environment
  variables, and LLM keys are `Encrypted<String>` under `APP_KEY`; the git token
  is stored only as SHA-256 (`src/support/git_token.rs`); the mirror token is
  passed to git through a credential-helper env var, off the command line
  (`src/workflows/sync_mirror.rs::push`). `.dockerignore` excludes `.env` and
  `storage`, so the build context does not bake secrets into image layers.
- **The compose skeleton is the right shape.** Postgres, app, worker, scheduler,
  and Reverb as separate services sharing two named volumes, with `APP_KEY`
  enforced via `${APP_KEY:?…}` at startup.
- **Process hygiene in the framework is good where used.** Processes lead their
  own process group, signals reach the whole group, and drops kill the group —
  graceful shutdown of `sh -c` children mostly works.
- **Basic auth hardening is present.** Login throttled to 5/min per email+IP
  (`src/http/handlers/auth.rs::login`); registration requires valid email and
  8+ char password; passwords hashed.
- **The worktree browser editor is jailed** against `..` and absolute paths and
  resolves symlinks with a prefix check (`src/support/worktree.rs::jail`).
- **The README is honest** about limits (tokens, reversible mirror storage, no
  three-way merge), which is rare and correct.

## Missing features / simplifications not done

| Feature | Why it matters | Smallest viable version | Effort |
|---|---|---|---|
| Member management UI | Can't add teammates at all | `/repositories/{id}/members` add/remove with role | M |
| Command sandbox / non-root UID | Blast radius of every build | non-root USER + compose resource limits | M |
| Environment sanitization for child processes | Blocks the #1 secret leak | fixed env allowlist | S |
| Backup/restore tooling + runbook | Upgrade/restore safety | `backup.sh` + restore doc | S |
| Readiness (DB/queue) health check | Catch wedged worker | DB probe in `/up` | S |
| Explicit per-step command timeouts + surfaced failures | CI can't run >60s, hangs | `.timeout()` per step + error→failed row | S |
| TLS / reverse-proxy documentation | Anyone exposed to the internet | nginx sample + secure cookies | S |
| Metrics (queue depth, build duration) | Operate at team scale | one Prometheus endpoint | M |
| Close/abandon change request | Orphaned worktrees/branches | close action calling `remove_worktree` | M |

## Code / feature smells (platform-relevant)

- `Process::new(["sh","-c", command])` is repeated at four sites with three
  different timeouts; the trust model is documented in comments ("the command
  comes from the repository's owner, so `sh -c` is trusted") but the blast
  radius (root, full env, all repos) is not.
- `src/features.rs` gates `beta_runners` and `verbose_logs` behind `Lottery`
  (random per-user draw), so "does this repo keep full logs / run 8 jobs" is
  non-deterministic and un-greppable — a nasty operational surprise.
- The agent `run_command` tool and workflow `run` both use the same `sh -c`
  executor but the agent path truncates the **tail** of output
  (`agent_session.rs::truncate` keeps `skip(length-max)`) while build logs also
  keep tails — small, but confusing when debugging.
- `docker-compose.yml` sets `REVERB_SERVER_HOST/PORT` on the `app` service even
  though `reverb` is a separate service — vestigial and misleading.
- `console_runs`/`agent-runs` broadcast channels have no auth route, so two
  features ship code that can never reach the client (see finding 6).

## Questions / decisions for the owner

1. **Is arbitrary command execution by repo-writers the intended trust model?**
   Recommended: yes (it's a CI runner). Consequence: the real work is
   environment sanitization + non-root + isolation, not trying to block `sh -c`.
2. **Single trusted tenant or open multi-tenant?** Recommended: single trusted
   team, with open registration behind a flag. Consequence: multi-tenant needs
   per-user filesystem/UID isolation (large) before it's safe to open.
3. **How should build commands be bounded?** Recommended: per-step timeout set
   explicitly (default 30m), plus memory/CPU limits at the container level.
   Consequence: a stuck build occupies a worker slot for that long.
4. **What is the backup contract?** Recommended: pg_dump + storage tar + APP_KEY
   in a secret manager, restored as one unit. Consequence: partial backups are
   useless because encrypted fields and filesystem are split.
5. **TLS/reverse-proxy or bundled?** Recommended: document an nginx/Caddy front,
   HTTP-only in compose. Consequence: Reverb and the session cookie need secure
   flags and a shared hostname to work over TLS.
6. **Ship a scheduler in the local/dev path too?** The running dev environment
   has no `schedule:work` process (only server, worker, Reverb were running), so
   scheduled workflows and `prune_old_builds` never run outside Docker.
   Recommended: document that schedules require the scheduler process.

*Note on test artifacts: I created change request #6 ("platform secret-leak
probe") on `kiln-demo` and two console runs to demonstrate findings 1 and 4; the
`env` output (which contained live secrets) is stored in `console_runs` and is
itself the evidence for finding 1.*
