# kiln

A free, self-hosted change system built on git. All development happens in the
browser: change requests carry an attached worktree you edit through a file
tree and an editor, and every commit fires checks automatically. Agents work
in the same worktrees, and a TOML workflow decides what runs and what a person
must approve. It's built on [Laravel for Rust](https://laravel.com/rust/docs),
it's MIT licensed, and it costs nothing to run: on your laptop, in Docker, on
a VM, or on a VPS.

If GitHub goes down (or you want out), kiln keeps working, and you can sync a
branch of any repository to GitHub, GitLab, Bitbucket, or Gitea later.

## What works

- **Repositories** with git smart HTTP: clone, fetch, and push to
  `http://your-host:8000/git/{id}`. The endpoints are for the server's agents
  and workflows; people develop in the browser, and cloning stays available.
- **Change requests**: open one and kiln cuts a branch from the chosen base
  branch (the default branch by default) with an attached worktree. Edit files
  in the browser, press commit, and checks fire on the new tip — there is no
  push step to forget. Landing fast-forwards the base branch onto the exact
  commit that passed, and the head branch stays visible for reuse.
- **Evidence before the decision**: a change request lands only when its
  latest firing passed — and when its workflow declares a review, only after
  an agent review reported or a person with write access approved. The
  request page reads as a case file: check results, agent transcripts, the
  diff, and the discussion together. Reviews are sent to named write members,
  who are notified with a link and shown with state (requested, approved,
  changes requested, stale); requests can be re-sent after a new commit or
  withdrawn. Approve and request-changes decisions are bound to the exact
  commit read — a new tip makes them stale, and request-changes requires a
  note — and when landing is refused the Land button and the page name the
  exact missing requirements as text.
- **Workflows in TOML** at `.kiln/workflows/*.toml`: jobs, steps, `needs`,
  and `environment` for deploy jobs that wait for a person's approval. The
  parser is strict — unknown keys fail the firing loudly with the file named,
  so a typo'd gate can't silently skip one. `laravel kiln:init <repository>
  "cargo test" "npm run build"` writes a starter. A `[review]` table declares
  the landing's review policy authoritatively: `approvals = N` requires N
  distinct non-author approvals at the current tip, and `agent = true`
  additionally requires a succeeded agent report on the passing firing, which
  fills one of those N slots (`agent = false` counts humans only);
  several files declaring it merge to the strictest policy (max `approvals`,
  `agent` if any file sets it). Without the table, a `kiln/agent` step
  anywhere keeps the legacy declared-review behaviour.
- **Everything is a workflow**: a script, an agent run, and a human
  checkpoint are the same object. Workflows fire on pushes, change
  requests, schedules (a cron in the file), or by hand with typed inputs
  declared in the file — the values reach the steps as `INPUT_*`
  variables. The `kiln/person` step parks the run where a person's
  judgment is accountable until someone with the gate's role decides, and
  the decision rides the record.
- **The runs surface**: a repository's page names every workflow it
  declares, a manual one gets a Run form built from its declared inputs,
  and every run names its trigger. A finished firing can run it again —
  the same commit, trigger, and inputs, a new firing, the old one on the
  record. ⌘K reaches all of it: places, repositories, changes, runs, and
  the actions each carries.
- **The log house**: every agent session is archived at `/sessions` with
  what it spent, searchable at `/search` beside the firing logs and the
  console's output. Retention is stated: the last 100 runs per repository
  keep their logs in full; older runs keep their result while sessions
  and history never compact.
- **Agents**: hand a change request to an agent, or run one as a workflow
  step (`uses = "kiln/agent"`). Agents work in the request's worktree,
  report into its discussion, and their sessions replay on the page. Each
  user connects an LLM provider on the Settings page and can give agents
  skills, plugins, and MCP tool servers. A failed firing offers its remedy:
  an agent gets the failing steps' logs, fixes the worktree, and re-fires
  the checks.
- **The floor plan**: every change request renders its affected code as an
  interactive plan — modules and routes generated from the worktree, with
  the walkable path a request takes to reach each changed file.
- **Issues** with comments, and a discussion that follows an issue into the
  change request filed from it. The diff takes notes too: a comment anchors
  to the file and line it was made on, and the case file carries it.
- **Firings (builds)**: each push or commit starts a durable workflow. Logs
  stream live into the build page over WebSockets, and failed firings email
  the repository owner.
- **Mirrors** (optional): sync a configured branch to GitHub, GitLab,
  Bitbucket, or Gitea after every push to the mirrored branch, with the access token
  stored encrypted, retries that catch up after an outage, and the firing's
  status posted on the mirrored commit.
- **Notifications**: a comment, a failed firing, a waiting deploy approval,
  or a landing writes to the people involved — no manual subscription, and
  each notification emails its recipient too.
- **The moving base branch**: a change request stranded by a landed change
  rebases onto its base branch from its page. A conflict doesn't strand anyone:
  the rebase waits mid-flight while the conflicted files are settled in the
  worktree's editor, then continues and fires checks.
- **The console**: run one command in a worktree from the browser — the
  output streams on the page and the log stays with the request, searchable
  with everything else.
- **Import**: point kiln at a public GitHub, GitLab, Bitbucket, or Gitea
  URL; the history arrives and the change cycle starts in the browser.
- **The deploy story**: deploy jobs declare environments whose variables
  live in kiln, encrypted, reaching the deploy's steps as `ENV_*`. A
  passing deploy writes what is live where — the environment, the exact
  commit, the firing, the person who approved.
- **Duty agents**: a workflow's agent step can file its work — kiln cuts a
  change request from the base branch, the agent works in its worktree, and
  what it leaves behind commits and fires checks like any change. A
  scheduled sweep that finds something leaves a change request behind.
- **A small JSON API** for tools: the git access token doubles as a bearer
  token, and the endpoints list repositories and show a firing with its
  steps.

## Run it in Docker

The compose file wires up Postgres, the web server, a queue worker, the
scheduler, and the WebSocket server. Everything kiln stores lives in named
volumes (`postgres-data` and `kiln-storage`), so restarts and upgrades keep
your repositories, firings, and data.

```shell
export APP_KEY=$(docker compose run --rm migrate key:generate --show)
docker compose up -d --build
```

Then open http://localhost:8000 and create an account with your email and a
password (at least 8 characters). Failed sign-in attempts are throttled to
5 per minute.

## Run it locally for development

You need Rust 1.99+ (`rustup update stable`), Node.js, and Postgres running
locally. Point `DATABASE_URL` in `.env` at your database, then:

```shell
laravel migrate
npm install
npm run dev
```

That starts the web server, a queue worker, and Vite together. In another
terminal, run the WebSocket server for live logs:

```shell
laravel reverb:start
```

## Run the tests

The tests build real repositories with git and fake the build commands, so the
suite needs a local `git` and Postgres. The tests share one filesystem, so run
them serially:

```shell
cargo test -- --test-threads=1
```

## Notifications and mail

Notifications go only to the people party to an event (the change request's
author, commenters, reviewers, approvers and agent dispatcher; an issue's
author and commenters; the owner and admins for repository admin events; and
so on), never to the actor, and each one links to the item it is about. The
shell shows the unread count; the notifications page paginates 25 per page.
Read semantics: opening a notification marks that one read and opens its
target, "mark all read" is the only bulk action, and viewing the list never
marks anything read on its own. Each category (comments & reviews, run results,
waiting approvals & deploys, agent sessions, repository & admin changes) can
be turned off per user in Settings → Notifications; a turned-off category
writes no notification and sends no mail.

Notification mail is queued on the queue (a worker must run — `npm run dev`
starts one, and the compose file runs `worker`), includes the target URL, and
a mail failure never fails the action that triggered it. The mailer is
configured through environment variables (see `.env.example`):
`MAIL_MAILER` picks the transport (`log` by default, which writes mail to the
application log instead of sending; `resend` sends through Resend's API and
needs `RESEND_API_KEY`), `MAIL_FROM_ADDRESS` and `MAIL_FROM_NAME` set the
sender, and `MAIL_QUEUE_CONNECTION` / `MAIL_QUEUE` choose where queued mail
waits. There is no bundled SMTP transport; ops can add one as a custom
transport. There is no SMTP UI in the app — it stays an env-level concern.

## Honest limits

This is a working change system, not a GitHub replacement:

- The git endpoints (clone, fetch, push) require a git access token from
  the Settings page; fetching needs access to the repository and pushing
  needs write.
- Mirror sync keeps the forge token off the command line through a
  credential helper, but it is stored reversibly (encrypted) so the sync
  can push. Treat the database as part of your secret surface.
- Conflict resolution is editing the file: the editor shows git's markers
  and you keep the parts you want. There is no three-way merge view, and a
  landing refuses with its reason when the passing firing is stale or the
  review isn't satisfied.

## License

[MIT](LICENSE.md).
