# kiln plan — the browser-first pivot

Written after the December 4 review (docs/review.md) and the direction set
in brainstorm: **all development happens on the server, reached from the
browser. Nothing local is required.**

## Decisions locked in

1. **Browser-first development.** The worktree attached to a change request
   is the editing surface: a file browser and editor in the app, commits
   made with a button. Every commit fires checks automatically — the
   worktree-commit gap (review finding 2) disappears because there is no
   push step to forget. Cloning and pushing stay available for people who
   prefer local tools, but nothing assumes them.
2. **Dashboard home, not a feed.** The home page gives one-glance access to
   repositories, open change requests, and notifications. The cross-repo
   event feed is not the home.
3. **No journey object.** The event log stays — it is the history of the
   repository, shown on the repository page — but "journey" is not a
   first-class object or a dashboard. In the UI, the log is called
   **history**; "journey" lives only in prose where it reads well.
4. **Agent session inline.** The change request page embeds the latest
   agent session (collapsed transcript), so a human never leaves the
   request to see what the agent did.
5. **Naming:** metaphor stays in the identity; GitHub-familiar words
   appear on first mention per page. A pull request is a change request.
   Repositories are not called products.
6. **Not a public forge.** kiln is a git-based change system. Mirrors stay
   — they sync a configured branch to another forge (the default branch by default,
   configurable per mirror), and commit statuses are posted there. But the
   git endpoints are no longer a user surface: they exist for the agents
   and workflows running on the server. All human development is in the
   browser.

## Where the product stands

Shipped and reviewed (docs/review.md): in-app accounts, per-repository
branch sync to four forges, token-authenticated git endpoints for the
server-side agents, change requests on any base branch with attached
worktrees, TOML workflows with deploy-approval
gates, agent dispatch with session replay, the MCP server, and the event
log recording everything.

Review findings open: unknown workflow keys are silently ignored (1),
worktree commits never fire checks (2 — closed by this pivot), the no-CI
warning doesn't read workflow files (4), the dispatch conflict is a bare
"Conflict" page (5).

## How we work

The assumptions behind how kiln is built — and what the workflow model
encodes:

- **ATDD / BDD / TDD.** Acceptance criteria first at the feature level,
  behavior specifications for the flows, tests under every change. The
  test suite is the specification: 48 tests and counting, run serially
  against isolated databases.
- **CI.** Every commit fires checks — pushes to any branch, change branches,
  worktree commits alike. Nothing merges without a passing firing.
- **CD — delivery, not deployment.** A passing change on the base branch is
  deliverable by definition: the landing fast-forwards the base branch and the
  change is done. Continuous deployment is just a particular
  configuration of the workflow — a deploy job with no gate — while
  production deploys default to a person's approval. Both are
  configurations, not separate concepts. Deploy jobs run from the default
  branch.
- **Any-branch development** (issue #9).
  Change requests base on any existing branch — the default branch by default —
  and use a new `change/N` head cut from the base or an existing branch as the
  head. Landing fast-forwards the chosen base and keeps the head branch; branches
  are ordinary visible work-in-progress. The default branch stays protected from
  direct pushes.
- **Browser-first.** All development happens on the server, reached from
  the browser; cloning stays as the optional path.
- **Commit attribution.** Commits made from the browser (worktree commits,
  rebases) are authored by the signed-in user. Commits made by kiln itself —
  agent steps and workflow-driven operations — use the dedicated agent
  identity `kiln-agent <agent@kiln.local>` (constants `AGENT_COMMIT_NAME` /
  `AGENT_COMMIT_EMAIL` in `src/support/mod.rs`), so agent work is always
  distinguishable in the history.

## Evidence before the decision

A change request isn't accepted on a person's say-so. The decision to land
it is made against **evidence the kiln itself produced**: the firings and
their steps, the agent sessions and what they found, the discussion, and
the commit history — all of it already recorded on the request. The rules:

- The **Land** action stays disabled until the evidence clears: the latest
  firing passed, and — when the repository's workflow declares a review
  step — an agent session has run and reported.
- Evidence is **attached, not linked elsewhere**: the request page shows
  the check results, the agent transcripts, and the discussion together,
  so the reviewer reads the case file, not a list of links.
- Every piece of evidence is kiln-produced and kiln-recorded: it comes
  from firings, agent sessions, and the discussion — all already in the
  history — never from a claim on a form.
- A landing **cites its evidence**: the history entry for a landing names
  the firing and the agent runs it was decided on.

Done when: landing a change request without a passing firing is
impossible (already true), and landing without a declared review is
blocked with the reason shown — the request page reads as a complete case
file before the decision.

## R15. The code as an interactive floor plan

Reading a diff tells you which lines moved; it doesn't tell you where
you are in the building. Kiln renders the repository's code as an
interactive C4-style diagram — the plan view a reviewer walks instead of
a wall of files:

- **The repository floor plan**: containers and components drawn from
  the code itself — module boundaries, who-calls-what, the paths a
  request takes through the system — generated from the worktree, never
  hand-drawn, regenerated as the code moves.
- **The change request's rooms**: the same plan narrowed to the affected
  code — the files and functions a change touches, lit up, with their
  callers and callees one step out, so review starts from impact, not
  from line one.
- **Execution paths**: through the affected code, the routes a request
  actually takes (handler → action → model → job) render as walkable
  paths on the plan, so a reviewer can trace what runs when a check
  fires without opening a single file.
- **In the case file**: the diagram is part of the change request's
  evidence — interactive in the browser, and the landing's history entry
  cites what the plan showed.

Inspiration: the floorplan agent plugin — code presented as navigable
space rather than text. Done when: opening a change request shows the
affected code as an interactive plan with execution paths, generated
from the worktree.

## R14. TOML workflow format

The workflow format is **TOML** — same semantics people know from GitHub
Actions (triggers, jobs, steps, `needs`, environments) with TOML's plain
tables and fewer indentation traps. Files live at
`.kiln/workflows/*.toml`, read from the branch the firing runs on; the
YAML reader is replaced entirely.

- The schema: `name`, `on` (`"push"`, `"change_request"`, `"manual"`, or a
  list/table with `branches`), `[jobs.<name>]` with `steps` (`run` shell
  commands, `uses = "kiln/agent"` with `with.prompt` for agent
  dispatches), `needs` for dependencies, and `environment` to mark a
  deploy job. Jobs run in parallel by default.
- Strict parsing: unknown keys fail the parse loudly with the file named —
  the ungated-deploy mistake (review finding 1) can't happen silently.
- `kiln init` writes the starter `ci.toml`.

Done when: the starter `ci.toml` fires jobs from a push, a deploy job
with an `environment` waits for approval, and a typo in the file fails
the firing with the file named.

## R8. The kiln design language

The app's UI is functional and ugly; it should read like the site: the
same warm dark surfaces, the same ember identity — and it must not read
like GitHub. The differentiators are metaphor-native components, not a
reskin:

- **Cones for checks.** Pyrometric cones — the real pottery instrument —
  replace green/red check dots. A cone stands while a firing runs, bends
  when it passes, and slumps when it fails. Nobody else has this.
- **The heat dial.** A running firing shows a temperature-style dial that
  climbs as steps pass, instead of a progress bar. Landed firings cool to
  a settled state.
- **The coal bed.** A repository's recent history renders as a horizontal
  strip of embers — one per firing, glowing by recency and result — not a
  vertical activity list.
- **The chamber.** A repository's home is a stylized kiln cross-section:
  open change requests are loads sitting in the chamber, firings glow
  while they run.
- **Command palette.** `⌘K` opens a palette for navigation and actions —
  repos, change requests, dispatching agents — so power users never touch
  the mouse.
- Warm dark surfaces throughout: mono for anything a machine produced,
  sans for anything a human reads; generous spacing, thin warm hairlines.

Done when: a stranger lands on the dashboard and can follow the journey of
a change without instruction — and a GitHub user recognizes instantly that
this is something else.

## R10. In-browser development

The pivot itself, and the interface that carries the brand.

- A change request's **Files** tab shows its worktree: a file tree and an
  editor (CodeMirror, dark, ember accents) for text files; binary files
  show size and a download link. The editing surface is where the
  clay-and-fire identity is felt, not just seen.
- **Commit is a button**: message input, commit lands in the worktree on
  the change branch, and checks fire immediately — no push step exists.
- New files and renames are supported; deleting asks first.
- The worktree's git status shows as changed/staged files so nothing is
  lost on refresh.
- Clone and push remain available (the clone box keeps its copy button),
  and a push to the change branch still fires checks — the two paths
  converge.
- Tests: commit through the UI fires checks; a second commit replaces the
  first as the branch tip; the editor loads the worktree's actual files.

Done when: a person opens a change request, fixes a file in the browser,
presses commit, watches checks fire and pass, and lands — phone to
production, no terminal anywhere.

## R11. The dashboard

The home page, replacing the event feed.

- Three sections: **repositories** (name, description, open-change count),
  **change requests** (open ones across the user's repositories, with
  check status), and **notifications** (unread first).
- Empty states carry the kiln art and the next action.
- The repository history (the event log) moves to the repository page,
  where it belongs.

Done when: a returning user lands on the dashboard and reaches any open
change request in one click.

## R12. Notifications

- A notification is written when something the user is party to changes: a
  change request they opened or commented on gets a comment, an agent
  handoff finishes, checks fail on their branch, a deploy waits for their
  approval, a change request lands.
- Sourced from the existing event recorders — the same record that writes
  history writes notifications to participants — so nothing is tracked
  twice.
- Unread count in the app shell; the list marks read on view; email
  delivery comes later.

Done when: a comment by a teammate produces a notification for the change
request's author without any manual subscription.

## R13. Review-finding fixes

- Workflow files reject unknown keys (finding 1) — a typo fails the parse
  loudly with file and line named.
- The no-CI warning reads workflow files too (finding 4).
- The dispatch conflict routes back to the page with its guidance
  (finding 5).

## Order

R10 first — the pivot makes everything after it natural. R11 and R12
follow (they share the dashboard), then R13 as cleanup. The interface pass
(R8) continues alongside: it now designs for the editor and the dashboard.

---

# The workflow phase — written December 9, 2026

From the brainstorm on what kiln is: a place for your code to live, and to
run your agents and your CI checks in a workflow-like way — a script and
agent workflow space that also holds your code, with the whole change cycle
in the browser. Not a GitHub replacement: GitHub houses the social graph;
kiln houses work — and the logs of the work.

## Decisions locked in

1. **Everything is a workflow.** A script, an agent run, and a human
   checkpoint are the same object: steps in a TOML workflow. They share
   jobs, `needs`, environments, gates, logs, and the run record. "Agents as
   coworkers" is the language people read — dispatch buttons, session
   transcripts, handoffs — never a separate subsystem. There is no Scripts
   surface: a script is a workflow whose steps are `run`, and every
   workflow can be run on demand.
2. **The run is the unit of history.** One page per run stitches, in order:
   the step logs, the agent sessions the run spawned, the human decisions,
   and later the artifacts it kept. A change request's case file reads the
   same record, not a parallel one.
3. **The log house.** Every session and every run is archived and
   searchable on its own — agent transcripts and step logs alike — each
   linked to the work it served. A duty agent's session may belong to no
   change request; the archive, not the request, is the primary surface.
4. **Human checkpoints sit where the decision belongs to a person**: where
   the judgment is important, accountable, or decided — a deploy gate, a
   plan approval before an agent spends hours, a landing. The step is
   general (`uses = "kiln/person"`); the placement is the workflow
   author's call, and the first slice carries it.
5. **The lifecycle gaps close in the browser**: line-anchored discussion on
   the diff, one-off commands in the worktree — captured as logs, like
   everything else — and import from another forge.
6. **Dogfood, keep both.** Kiln's own CI moves into kiln workflows; the
   GitHub Actions file stays for the mirror. Both run the same commands;
   kiln is the source of truth for what they are.

## R16. The workflow language grows (TOML stays the language)

The schema keeps its strictness — unknown keys fail the parse loudly with
the file named — and grows three shapes:

- **Schedule**: `on` gains `"schedule"` with a cron table —
  `[on.schedule] cron = "0 3 * * *"` — fired by the scheduler kiln already
  runs. A scheduled run works the default branch.
- **Manual with inputs**: `"manual"` gains typed inputs declared in the
  file — `[inputs.<name>]` with `type` (string, number, boolean, choice),
  `default`, `required`, and `description`. The Run button renders the
  form; the steps read the values.
- **The person step**: `uses = "kiln/person"` with `with.message` (the
  question put to the person) and `with.role` (the minimum membership role
  that may decide; default write). The run waits. A member with the role
  approves or rejects with a note; a reject fails the run, and the note
  rides the timeline and the history. One decision per person per step,
  recorded.

Done when: a scheduled workflow fires itself on its cron; a manual run
takes inputs through a form and the steps see them; a person step blocks
the run until someone with the role decides, and the decision is on the
record.

## R17. Runs: one surface, one record

- The repository page gains **Workflows** and **Runs**: every workflow the
  repository declares, a Run button with the input form for manual ones,
  and the run list naming its trigger — push, change request, schedule,
  manual, webhook later.
- The run page is the timeline: steps in order with their logs, agent
  sessions nested where they ran, person decisions inline, deploy
  approvals, and the landing it led to. A failed job re-runs from the page.
- The firing keeps being the record; it gains a trigger kind and the
  manual inputs it ran with.
- Done when: a stranger opens a run and reads everything that happened, in
  order, without leaving the page.

## R18. The log house

- **Sessions**: every agent session as its own page and a list — filtered
  by repository, run, change request, and status; tokens spent; the work it
  served, linked both ways.
- **Search**: one box over agent transcripts and step logs. Code
  identifiers don't stem — "src/models" must match the line that holds it
  — so the index is trigrams (Postgres pg_trgm), a substring question,
  rather than word-token full-text.
- **Retention with intent**: per repository, keep the last N runs in full
  and compact older step logs to their result; sessions and history events
  stay. The default is stated, not silent.
- Done when: a session with no change request is findable, readable, and
  searchable; a year of logs has a stated fate.

## R19. The lifecycle gaps

- **Line comments**: discussion anchored to diff lines on the diff page,
  carried into the case file like the request's comments are.
- **The worktree console**: run one command in a worktree from the
  browser, output streaming on the page, captured as a log attached to the
  request — the machinery agents already use, handed to people.
- **Import**: point kiln at a GitHub, GitLab, Bitbucket, or Gitea URL; it
  clones, hosts, and the change cycle starts in the browser.
- Done when: a reviewer comments on a diff line, someone installs a
  dependency from the browser, and a repository arrives from GitHub with no
  terminal anywhere.

## R20. Dogfood

- `.kiln/workflows/ci.toml` carries this repository's checks: the serial
  cargo suite, the clippy pass, the frontend typecheck and build.
- The GitHub Actions file stays: it builds the mirror. Both run the same
  commands; kiln's workflow is the source of truth for what they are.
- Done when: kiln's own change requests fire their checks in a running
  kiln, and the mirror's GitHub CI agrees.

## Order (workflow phase)

R16 first — the engine the rest records. R17 surfaces it, R18 houses what
it produced, R19 closes the gaps, R20 makes kiln eat its own cooking. The
search in R18 rides on the records R16 and R17 produce; the console in R19
reuses the streaming the run page carries. Human checkpoints ride R16, as
decided.

---

# The deployment phase — written December 9, 2026

The workflow phase shipped; what's left of the thesis is what happens after
the checks pass, and the kiln running for real.

## R21. The deploy story: environments with targets and a what's-live record

A deploy job today waits for a person and runs shell commands — but the
environment is only a name. The story:

- **Environments carry targets**: a repository declares an environment's
  variables (stored encrypted, the way mirror tokens are), and the deploy
  job's steps receive them as `ENV_*` variables — the deploy commands talk
  to their target without the secrets ever entering the workflow file.
- **The what's-live record**: every deploy that passes writes a
  deployment — the environment, the exact commit, the firing, the person
  who approved. The repository page answers "what is live where, since
  when" at a glance.
- Done when: a deploy job's steps see their environment's variables, a
  passing deploy records the deployment, and the repository page shows
  what's live where.

## R22. Duty agents: scheduled work that files change requests

Agents already run as workflow steps on a schedule. What they can't do is
leave their work behind: a nightly sweep that finds something has nowhere
to put it.

- A workflow can mark an agent step as filing its work: the agent works in
  a worktree cut from the base branch, and when its session finishes with
  changes there, kiln opens a change request from that worktree — branch,
  commits, and a discussion the session's findings land in — and the run's
  timeline links to it.
- Done when: a scheduled workflow's agent that changes files leaves a
  change request behind, linked from the run that produced it.

## R23. The kiln, running: serve it locally and fire the dogfood

The dogfood workflow is a file until a kiln hosts this repository.

- The project serves locally: database, web server, queue worker,
  scheduler, and WebSocket server, the way the README's development setup
  describes. A person and a repository exist, reachable at
  http://localhost:8000.
- This repository is pushed into the local kiln through its git endpoint,
  the dogfood `ci.toml` fires on the push, and the checks run — the kiln
  checking itself with itself.
- Done when: http://localhost:8000 shows a real repository whose dogfood
  firing ran the fmt, clippy, test, and frontend jobs.

## R24. The palette carries the concepts: ⌘K as the front door

The command palette lists repositories and change requests. The important
concepts and workflows deserve first-class, one-keystroke reach:

- **Places**: runs, workflows, sessions, search, notifications, settings,
  new repository — every first-class page reachable without the mouse.
- **Per-repository actions**: run a workflow by hand, open the worktree's
  console, watch what's live.
- **Per-change-request actions**: read the diff, comment, rebase onto the
  base branch, land, dispatch an agent.
- **Per-run actions**: re-run, dispatch an agent, follow the sessions it
  spawned.

The palette stays one flat list with a filter; every entry states what it
does and lands on the page that does it.

- Done when: a power user drives a whole change cycle — open a request,
  edit, commit, console, comment on the diff, rebase, land, dispatch an
  agent, re-run — without leaving the palette for navigation.

## Order (deployment phase)

R23 first — the kiln, running, is the test bench the other two prove
themselves on. R21 gives the deploy story its target and its record. R22
gives the agents their autonomy. R24 wires the palette as the front door
over all of it. Each slice commits green.
