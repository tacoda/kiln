# kiln plan

## Focus

The app centers on the journey of each change. Repositories, issues,
builds, mirrors, and agents all exist to move a change through its journey,
and the journey — not the repo view — is what the app organizes around.

kiln is for **people and agents working together**. A human can create a
change request themselves; an agent can make one from a run. The value
point is the collaboration of the whole team — humans and agents — on each
product they keep a repository for: one shared journey log, the same
reviews and findings visible to both, and roles that say who may do what
regardless of who (or what) is asking.

kiln is also an **agent dispatcher**: agents run on the same queue and
pipeline machinery builds run on, dispatched per change, with their session
logs recorded on the journey. Agents need the internet (they talk to LLM
providers); everything else runs happily without one.

**Kiln is to the agent what git is to code: history.** Git records what
happened to the code; kiln records what happened to the work — every
command, every agent session, every decision, every review. An agent
without history repeats itself; with kiln, it walks in knowing exactly what
was already tried.

The word is **journey** on purpose: it says *history* without ceremony.
Kiln and fire stay in the visual identity, not the vocabulary.

And kiln tracks everything: every push, build, step, agent run, issue,
change request, comment, merge, mirror sync, and git operation lands on
that change's journey log as it happens. Nothing about a change happens off
the record.

Where kiln goes next, in order. Each requirement lists its work items and how
we'll know it's done. Scope decision already made: no OAuth; accounts live in
the app.

## R1. Accounts in the app (drop OAuth)

Email and password sign-up and sign-in, no external identity provider.

- Make `users.password` required again; drop the `provider` / `provider_id`
  columns and the social-login routes, handler, and `.env` keys.
- Registration page and handler (`Valid<T>` with `Password` field, bcrypt
  rounds from config).
- Login page and handler using `Auth::attempt`, with
  `rate_limit::check` / `hit` / `clear` throttling failed attempts
  (5 per minute per email + IP).
- Login page marked `#[laravel::auth::page(login)]` so `Authenticate` keeps
  redirecting guests correctly.
- Tests: register, log in, log out, wrong password throttled, guests
  redirected.

Done when: a new user can sign up with email and password and land on the
dashboard, and no GitHub OAuth code remains.

## R2. Every repository gets mirrored

Mirroring stops being an add-on. Creating a repository includes choosing the
target forge (GitHub, GitLab, Bitbucket, or Gitea), and kiln keeps the remote
in sync.

- Move the forge/remote/token fields onto the repository creation flow (token
  stays encrypted, `Encrypted<String>`; may also be left empty for push-optional
  repos).
- Sync triggers: after every successful push (extend `AfterPush`), on the
  15-minute scheduler, and manually from the repository page.
- The sync workflow keeps its retry ladder (1m, 10m, 1h, 6h) so an outage on
  the far end is caught up automatically.
- Keep a "mirror disabled" toggle for repos that shouldn't leave the machine.
- Tests: creating a repo with a mirror starts a sync; push triggers a sync;
  a failed push retries.

Done when: creating a repo with a forge target produces a synced remote
without any extra setup.

## R3. Bitbucket and Gitea forge targets

The `Forge` enum gains `Bitbucket` and `Gitea`, with the right URL schemes and
status reporting for each.

| Forge | Push URL | Status API |
| --- | --- | --- |
| GitHub | `https://x-access-token:{token}@github.com/{repo}.git` | `POST /repos/{repo}/statuses/{sha}` |
| GitLab | `https://oauth2:{token}@gitlab.com/{repo}.git` | `POST /api/v4/projects/{id}/statuses/{sha}` (needs the numeric project ID) |
| Bitbucket | `https://x-token-auth:{token}@bitbucket.org/{repo}.git` | `POST /2.0/repositories/{repo}/commit/{sha}/statuses/build` |
| Gitea | `https://{token}@{host}/{repo}.git` (or basic auth) | `POST /api/v1/repos/{repo}/statuses/{sha}` |

- Extend `Forge` and the mirror form (per-forge remote placeholder and help
  text).
- Replace the GitHub-only `actions::build_status` with a per-forge reporter;
  the build workflow calls it the same way it does today.
- GitLab's API wants a numeric project ID; either store it alongside the
  remote or resolve it once via the API when the mirror is saved.
- Tests: a per-forge unit test for the URL builder, and one `client::fake`
  test per forge hitting the right status endpoint.

Done when: each of the four forges accepts a push from kiln and receives the
build's commit status.

## R4. Token-authenticated git endpoints (unlocks safe self-hosting)

In-app accounts make per-user access tokens natural, which closes the biggest
honest gap: git endpoints currently run without authentication.

- `POST /api/tokens` (or a settings page) mints a random token; store its hash
  (not the token) alongside the user, per the encryption guide's lookup rule.
- Git routes extract the token from HTTP basic auth, pass `REMOTE_USER` and
  `REMOTE_ADDR` into the `git http-backend` environment, and reject
  unauthenticated requests with `401` plus `WWW-Authenticate: Basic` so git
  prompts for credentials.
- Read (clone/fetch) stays open or token-gated as a repository setting; write
  (push) always requires a token held by a user with the `write` role.
- Tests: push without a token gets `401`; push with a viewer's token gets
  `403`; push with a writer's token lands.

Done when: a fresh clone-push cycle prompts for a token and enforces roles.

# docs/plan.md — append R5 after R4 section

## R5. Agents in the pipeline (agent-friendly kiln)

kiln should run agents the way it runs commands, so a workflow pipeline can
mix ordinary build steps with agent steps: "review this diff",
"triage this failure", "summarize the release notes", "open a fix-up PR".

- An **agent step** is a workflow step whose work is an LLM agent with a tool
  set. The agent runs inside the step, so it gets durability, retries, and
  live-streamed output for free — the same mechanics a build command gets.
- The tool set is kiln's own actions, exposed internally: read files from the
  fetched source, run a command in the build directory, create or comment on
  issues, open pull requests, post build status, dispatch a mirror sync.
- Agents are configured per step: which model, which tools, which prompt
  template. Prompts live in `resources/views` or a prompts module so they
  version with the app.
- Agent output is structured (JSON validated into a typed result), so the
  workflow can branch on it — a failing review agent can close the merge
  attempt, a triage agent can file an issue and continue the build.
- Every agent call records its prompt, tool calls, and token cost on the
  build step, so runs stay auditable and reproducible.

### Connecting to LLM providers

Agent steps need credentials for the model providers, and kiln should accept
both ways users actually connect:

- **API keys**: paste a provider key (Anthropic, an OpenAI-compatible
  endpoint) on the settings page; stored encrypted with `Encrypted<String>`,
  never serialized into pages or logs.
- **OAuth**: where a provider offers it, sign in through OAuth so users
  don't hand raw keys to kiln. The social-login machinery gives the
  redirect/state/token handling; a custom provider driver per LLM provider
  fits the same `Driver` shape.
- Credentials can come from the environment too (`ANTHROPIC_API_KEY` and
  friends) for self-hosters who configure at deploy time.
- Per-scope selection: an agent step names its provider; the runner resolves
  the credential in order — step config, user connection, environment.

### Tracking context like Entire.io's trails

Entire calls the whole journey of a change a trail. Kiln gets the same
capability under its own name, because the journey of a change through
kiln **is** a firing: the change goes in raw, the kiln heats it through
builds and agent steps, and something transformed comes out — merged,
rejected, or sent back for another round.

- A **firing** starts when a commit lands and accumulates everything that
  happened since: the builds and their step results, the agent runs with
  their prompts and findings, the issue and PR discussion, the mirror
  syncs, and the final state of the change.
- Every event in a change lands in its **journey log** — an append-only
  record written as the change moves, so the journey stays auditable rather
  than reconstructed after the fact. The log is comprehensive: pushes, builds
  and their steps, agent runs, issue activity, change request reviews,
  merges, mirror syncs, even the git operations behind them. If kiln did it,
  the journey records it.
- Agents receive the change's journey log as their context, so an agent in
  build #57 knows what happened in builds #53 through #56: what was tried,
  what failed, and what was already decided.
- **Agent session logs are captured.** An agent runs with a session of its
  own — prompts, reasoning, tool calls, outputs. kiln ingests that session
  stream the way it ingests build logs: live on the build page, stored
  verbatim on the step, so anyone can replay exactly what the agent did and
  why, and later agents can pick up where one left off.
- The journey log renders as a timeline, so people follow the same journey
  agents did.

**MCP stays an open question.** kiln exposing an MCP server (so external
IDE agents can drive kiln) and kiln *consuming* MCP servers (so agent steps
can use external tools) are both plausible, but neither is needed for the
core loop. Decide after R5's internal tools prove out.

Done when: a build can include an agent step that reads the pushed diff,
comments on findings in the build page, and opens an issue — all inside one
workflow run.

## Naming

The product language is plain: **journey** for the whole history of a
change, **change request** for a pull request. Everything else keeps its
GitHub name — repository, issue, build, commit status. Standard git terms
(branch, commit, clone, push, merge) stay standard too. Kiln and fire live
in the visual identity only.

## R6. Trunk-based development, by default

Agents collide when they share branches, so kiln defaults to trunk-based
development: **everything bases on `origin/main`**, and nothing lives on a
long-lived branch. The trunk is the only integration point, and changes land
back onto it quickly.

- The bare repository is the branch source of truth: kiln cuts every working
  branch from the current trunk with `git worktree add`, so the working copy
  shares the repository's object store instead of paying for a second clone.
- **Agent runs never share a branch.** Dispatching an agent cuts a fresh
  worktree on `agent/{run-id}/{slug}` from the trunk *at dispatch time*. The
  run's commits become a change request of their own: the verification
  firing must pass before anything lands, and the landing fast-forwards the
  trunk onto the passed commits. Two agents working the same change are
  serialized by the queue (workflow unique keys), so the next run always
  starts from the trunk the previous one just updated; their contexts never
  fork.
- **A change request is a set of commits on top of `origin/main` whose
  latest firing passed.** Creating one cuts `change/{number}` from the
  trunk; every push to the branch starts a firing, and the firing's result
  is recorded on the change request. When the latest firing passes, the
  request is landable: kiln fast-forwards the trunk onto the branch's tip,
  so the commit that ships is byte-for-byte the commit that passed. If the
  trunk moved while the branch was out (no fast-forward possible), the
  landing is refused — the author opens a fresh change request rebased on
  the newer trunk, which fires again before it can land. The branch is
  deleted on landing.
- Worktrees live under the repository's storage directory and are cleaned up
  when the change request merges, closes, or ages out — same lifecycle as the
  build directories.
- The base branch is always the repository's default branch (the bare
  repo's `HEAD`), so "origin/main" stays true whether the trunk is called
  `main`, `master`, or anything else.

Done when: an agent dispatched on a fresh repository produces commits on
top of `origin/main` whose firing passes, lands them on the trunk by
fast-forward, and a second agent dispatched immediately after bases on the
first one's result — no shared branches, no collisions, no manual git.

## R7. The MCP server

Decision made: kiln exposes an **MCP server**, so agents in IDEs and other
tools (Claude Code, Codex, anything MCP-speaking) can drive kiln directly
instead of scraping its UI.

- The same tool implementations R5 built for pipeline agents get a second
  front door: an MCP server that exposes them to external agents — read the
  journey log, list builds and their outputs, create a change request (which
  auto-branches per R6), file an issue, dispatch a kiln agent onto a change,
  read agent session logs.
- Transport is streamable HTTP on the same server, behind the same auth:
  git access tokens authenticate MCP sessions, so a tool's actions are
  attributed to a user and its authorization is the same policy set the UI
  uses.
- kiln as an MCP *client* stays out of scope until a pipeline agent needs an
  external tool; R5's internal tool set is the dependency, not the reverse.
- The MCP tools are the audit boundary too: every MCP-driven action lands on
  the change's journey log like any other event.

Done when: an external IDE agent can open a change request on kiln, dispatch
a kiln agent to work on it, and read the resulting journey — end to end over
MCP, with every step attributed and logged.

## R8. The interface pass

The app's UI is functional and ugly; it should read like the site: the
same dark shell, the same ember identity, and a structure that makes the
journey of each change the obvious main object.

- **App shell**: a fixed sidebar like the site's — kiln mark, journey feed,
  repositories, settings — with the user and sign-out at the bottom. No
  more full-page-reload navigation feel; Inertia partials and persistent
  layout.
- **Dashboard**: a journey feed first — the most recent events across the
  user's repositories (firing started, step passed, agent dispatched) —
  with repositories below it.
- **Repository page**: tabs for builds, issues, change requests, and
  mirror; a copyable clone box; status badges with one color language
  (amber running, green passed, red failed, gray pending).
- **Build page**: terminal-styled step panes (mono, ember accents), step
  durations, a live-updating view while the firing runs, and the journey
  entries underneath.
- **Agent run pages**: session log rendered as a transcript (prompts, tool
  calls, outputs), styled like the build terminal.
- **Empty states**: each one carries the kiln art and a one-line pointer to
  the next action.
- **Typography rhythm**: mono for anything a machine produced, sans for
  anything a human reads; consistent spacing scale across pages.

Done when: a stranger lands on the dashboard and can follow the journey of
a change without instruction, and the app is recognizably the same product
as the site.

## Order and sequencing

1. R1 first: it removes the OAuth dependency and everything after it keys off
   real in-app users.
2. R2 and R3 together: mirroring-by-default needs the extra forges to make
   sense as a default choice.
3. R4 after that: it's the security hardening pass that R1's tokens enable.
4. R5 after R4: agents ride on the pipeline and the credential storage R1
   and R4 establish.
5. R6 alongside R5's later stages: automatic branching serves both the
   change request flow and agent runs, so it lands once agents start
   producing changes.
6. R7 after R6: the MCP server exposes the tool set R5 built, and R6's
   auto-branching is what makes "create a change request" a one-call tool.
7. R8 last: the interface pass lands once the journey has all its sources
   (builds, agents, MCP), so the UI is designed around everything it must
   show.

Each requirement ships as its own slice behind a green test suite; CI runs
the same checks locally (`cargo fmt`, `clippy -D warnings`, serial tests,
frontend checks).
