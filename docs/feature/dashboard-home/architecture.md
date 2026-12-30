# Architecture brief: dashboard\-home

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
GET /repositories/new is registered in src/routes/web.rs before GET /repositories/{repository} so the static segment wins over the {repository} binding; it renders the new Inertia component Repositories/New
```
Governed slices: S1

#### D2

```text
Repositories/New has a Create section (name, optional description, starter_ci checkbox default on) and an Import section (name + public import_url); both post to POST /repositories; the create UI never sends or advertises the legacy per-line commands field or inline mirror fields
```
Governed slices: S1

#### D3

```text
The NewRepository input in src/http/handlers/repositories.rs keeps accepting legacy commands/mirror fields as optional for compatibility and adds starter_ci (default true); when commands is absent or empty and starter_ci is on, the seed writes a fixed editable starter .kiln/workflows/ci.toml (name CI, on push+change_request, one harmless echo step) instead of generating steps from commands; starter_ci off seeds README only
```
Governed slices: S1

#### D4

```text
Repository name validation adds unique(Repository::name) to the existing regex \A[\w.-]+\z and max_length(255) rules; failures surface inline through the Inertia form errors on Repositories/New
```
Governed slices: S1

#### D5

```text
Creation stays transactional with cleanup on failure as today: repository row plus optional mirror row in one db transaction, then create/seed on disk, and on any failure remove the repository directory, delete the row, and refuse with support::refused (409) naming the failing step
```
Governed slices: S1

#### D6

```text
The command palette destination create a repository (resources/js/components/command_palette.tsx) and every New repository link and empty state point to /repositories/new, replacing /#new-repository
```
Governed slices: S1, S2

#### D7

```text
dashboard::show drops the journey query and the journey prop; the Dashboard body order is heading + one primary New repository action (link to /repositories/new) plus the three-step-loop empty state, then open change requests, then repositories, then unread notifications
```
Governed slices: S2

#### D8

```text
Each open change request on the dashboard carries title, repository, branch, state, a link, and its latest check state (newest Build on its head_branch, same query shape as branches::summaries); each repository carries name, description, link, and an open-change count
```
Governed slices: S2

#### D9

```text
Unread notifications are the most recent few with a link to /notifications; each item links to its target when the underlying journey event carries change_request_id (/change-requests/{id}) or build_id (/builds/{id}), rendered only when present
```
Governed slices: S2

#### D10

```text
The journey event record itself is untouched: actions::record_journey keeps writing it and it moves to the repository History tab in a separate issue; only the dashboard feed and prop are removed
```
Governed slices: S2

### Constraints

#### K1

```text
Home (/) keeps the existing shell/layout; only the body is replaced; sections are capped (10 open change requests, 10 notifications) so the repository list sits above the fold on a normal desktop viewport
```

#### K2

```text
Out of scope: repository settings/edit/delete/mirror configuration, sample repository generation, remote import credentials; the new page does not advertise mirror fields and import stays public-URL-only (regex https?://)
```

#### K3

```text
Existing repositories with stored commands keep working: the commands column and the legacy fallback in src/jobs/after_push.rs (start_legacy_run) stay until a separate retirement issue
```

#### K4

```text
The server keeps accepting the create request with the same or updated fields; the UI must no longer send or advertise commands or mirror fields for create
```

#### K5

```text
Import preserves current behaviour and cleanup: bare git clone into the storage repos dir, configure_repository, record the repository.imported journey event, and on failure remove the directory, delete the row, and refuse
```

#### K6

```text
Repository creation still seeds a first commit (README + optional starter workflow) and cleans up on failure; name uniqueness and format are validated and errors surface inline
```

### Reuse

seed\_repository

src\/support\/git\.rs\:127

Extend

```text
extend with a starter-workflow seed path (fixed .kiln/workflows/ci.toml when starter_ci is on and commands is empty) while keeping the commands-generated path for legacy callers
```

NewRepository

src\/http\/handlers\/repositories\.rs\:14

Extend

```text
make commands optional, add starter_ci, keep mirror/import fields accepted for compatibility; no second input struct
```

store

src\/http\/handlers\/repositories\.rs\:36

Extend

```text
the create-vs-import branch and cleanup already exist; add the starter-CI seed branch and the new() page handler in the same module
```

palette

src\/http\/middleware\/handle\_inertia\_requests\.rs\:36

Reuse

```text
the readable-repository scoping (owner plus memberships) is reused by the dashboard query; no second scoping rule is introduced
```

summaries

src\/http\/handlers\/branches\.rs\:47

Reuse

```text
the latest-Build-per-branch query shape is reused for the latest check state on dashboard change requests
```

EmptyState

resources\/js\/components\/empty\_state\.tsx\:7

Reuse

```text
existing page components (EmptyState, FormField, Button, Tabs) are reused; Repositories/New is modeled on resources/js/pages/Workflows/New.tsx
```

refused

src\/support\/refusal\.rs\:16

Reuse

```text
the 409 refusal with an actionable message is the existing create-failure surface, kept for import and seed failures
```

### Impact

route

src\/routes\/web\.rs\:19

Changed

```text
add GET /repositories/new before /repositories/{repository} so the static segment wins
```

handler

src\/http\/handlers\/dashboard\.rs

Changed

```text
remove the journey query and prop; add open-change counts, latest check state, and notification target links
```

handler\-and\-input

src\/http\/handlers\/repositories\.rs

Changed

```text
add the new() page handler; NewRepository gains starter_ci and optional commands; store branches to the starter-CI seed
```

adapter

src\/support\/git\.rs\:127

Changed

```text
seed_repository gains the starter-workflow variant; create_repository/configure_repository/install_trunk_hook unchanged
```

page

resources\/js\/pages\/Dashboard\.tsx

Changed

```text
body replaced: heading + New repository action, open change requests, repositories, notifications; journey section and inline create form removed
```

page

resources\/js\/pages\/Repositories\/New\.tsx

Changed

```text
new focused Create/Import page for repository creation (file created by S1)
```

component

resources\/js\/components\/command\_palette\.tsx\:67

Changed

```text
create-a-repository destination href becomes /repositories/new
```

tests

tests\/repositories\.rs

Changed

```text
create/import go through the new page and the no-commands contract; add dashboard prop assertions (tests/dashboard.rs) and update tests/e2e/core-loop.mjs to create from /repositories/new
```

### Agreement

Dashboard Inertia props \(repositories\, change\_requests\, notifications\, journey\)

src\/http\/handlers\/dashboard\.rs \-\> resources\/js\/pages\/Dashboard\.tsx

Producer

Migrated

```text
journey prop removed; open-change counts, latest check state, and notification target links added; page updated in the same diff
```

Dashboard Inertia props \(repositories\, change\_requests\, notifications\, journey\)

resources\/js\/pages\/Dashboard\.tsx

Consumer

Migrated

```text
Dashboard.tsx drops the journey section and renders the new props; no other consumer of the journey prop exists
```

POST \/repositories form fields \(NewRepository input\)

resources\/js\/pages\/Repositories\/New\.tsx \-\> src\/http\/handlers\/repositories\.rs

Producer

Migrated

```text
the create form sends name, description, starter_ci only; no commands or mirror fields; the old Dashboard inline form is removed
```

POST \/repositories form fields \(NewRepository input\)

src\/http\/handlers\/repositories\.rs

Consumer

Migrated

```text
store keeps accepting legacy commands/mirror fields as optional; empty commands plus starter_ci seeds the starter ci.toml
```

palette shared prop shape \{repositories\, change\_requests\, runs\}

src\/http\/middleware\/handle\_inertia\_requests\.rs \-\> resources\/js\/components\/command\_palette\.tsx

Consumer

UnchangedCompatible

```text
the shared prop shape is unchanged; only the static create-a-repository destination href inside the component changes
```

### Not applicable

architectural_tests

```text
no structural linter or existing general law in this repo is violated by the change; dependency direction (handlers -> models/support, git/Inertia adapters at the edge) is unchanged, so no new architecture check is added
```

contract_tests

```text
all touched contracts (Dashboard Inertia props, POST /repositories form fields) live in one deployable and change in the same commit, covered by the primary oracle; the persisted schema is unchanged (commands column stays for the legacy fallback), so no contract test
```

prefactoring

```text
size M: prefactoring is advice; touched files keep the resource-oriented handler/model layout AGENTS.md declares and no behaviour-preserving move is needed before the change
```

### Boundaries

```text
Web routes in src/routes/web.rs: GET / (dashboard::show), GET /repositories/new (repositories::new), POST /repositories (repositories::store)
```

#### Driven ports

```text
models layer src/models (typed queries, create!, policies)
```

```text
git/filesystem adapter src/support/git.rs via laravel Process (git CLI)
```

```text
Inertia render port (pages under resources/js/pages)
```

```text
handlers depend inward on models and support ports; git and Inertia adapters sit at the edge and translate failures into Refusal/Redirect; no handler shells out to git directly — all git goes through src/support/git.rs
```

#### Failures

None.

### Observations

```text
GET / as a signed-in user renders the Dashboard Inertia page; the props payload is asserted in feature tests
```

Inertia page props \(component \+ props JSON\)

```text
rendered HTML alone cannot distinguish an absent journey prop from an empty journey list, so the oracle asserts on the props payload, not on visible text
```

### Equality

None.

### Constructors

None.

### Laws

#### L1

```text
A repository creation either leaves a repository row, a bare repository directory, and a trunk commit, or leaves none of them — a failed create cleans up after itself
```

Invariant

Infrastructure

src\/http\/handlers\/repositories\.rs\:\:store with src\/support\/git\.rs

##### Treatment

Finite

###### Cases

```text
failed import: 409, no row, no directory (tests/repositories.rs)
```

```text
failed seed: 409, no row, no directory
```

```text
happy create: row + directory + head_sha(main) Some + starter ci.toml when starter_ci on
```

```text
finite failure classes are covered by named feature-test cases; the happy path is asserted on the seeded trunk
```

##### Evidence

None.

#### L2

```text
The dashboard lists exactly the open change requests of the user's readable repositories, each with the newest Build on its head branch, and each repository with its open-change count
```

Invariant

Application

src\/http\/handlers\/dashboard\.rs

##### Treatment

Finite

###### Cases

```text
dashboard shows open CRs with latest check state and repos with counts for owner plus member
```

```text
dashboard shows no journey prop
```

```text
finite fixture cases over owner/member/membership setups in tests/dashboard.rs
```

##### Evidence

None.

### Refuted

None.

### Claims

#### C1

```text
After POST /repositories succeeds, the repository has a seeded trunk: a first commit with README.md and, when starter_ci is on, .kiln/workflows/ci.toml
```

```text
a repository without a trunk commit breaks the change-request flow and its dashboard link
```

src\/http\/handlers\/repositories\.rs\:\:store with src\/support\/git\.rs\:\:seed\_repository

```text
NewRepository form: name, optional description, starter_ci, optional import_url
```

support\:\:create\_repository \+ support\:\:seed\_repository \(or git clone for import\)

dashboard\:\:show\, change\_requests handlers\, branches\:\:summaries

```text
support::head_sha(id, main) is Some and support::workflow_files(id, main) contains ci.toml when starter_ci is on, asserted in tests/repositories.rs
```

```text
a hard process kill between row insert and seed can strand a row without a trunk: cleanup runs on the returned-error path only, no watchdog; accepted residue, owner repositories::store
```

### States

Admitted

```text
Repository.commands may be non-empty for repositories created before this change; the legacy fallback in src/jobs/after_push.rs still runs them
```

src\/jobs\/after\_push\.rs\:180

Excluded

```text
The create UI sending a per-line commands field or inline mirror fields for a new repository
```

resources\/js\/pages\/Repositories\/New\.tsx

### Models

None.

### Closure

```text
repository creation cleanup on failure
```

Safety

Pass

DesignedNotBuilt

```text
the cleanup path (remove directory, delete row, refused 409) exists in repositories::store and is kept; runtime observation owed by the failed-import and failed-seed cases in tests/repositories.rs at RED/GREEN
```

##### Evidence

None.

```text
GET /repositories/new
```

PublicReachability

Pass

DesignedNotBuilt

```text
the route is registered before the {repository} binding and the palette, Dashboard button, and empty states all link to it; buildable once S1 lands
```

##### Evidence

None.

### Risks

#### Y1

Stressor

```text
the git clone or seed process fails or is killed mid-create
```

```text
other repositories and other users' creates are unaffected: per-repository directory, row+mirror in one db transaction
```

```text
a 409 refusal naming the failing step, with the repository row and directory removed
```

```text
a half-created repository visible on the dashboard or pushable over http
```

```text
a hard kill between insert and cleanup can strand a row without a trunk; no watchdog exists today, accepted for size M
```

src\/http\/handlers\/repositories\.rs

### Architectural tests

None.

### Contract tests

None.

## Slices

### S1

#### Targets

resources\/js\/pages\/Repositories\/New\.tsx

Create

```text
focused Create/Import page for the new route
```

src\/routes\/web\.rs

Extend

```text
register GET /repositories/new before /repositories/{repository}
```

src\/http\/handlers\/repositories\.rs

Extend

```text
new() page handler; NewRepository gains starter_ci with optional commands; store seeds starter CI and keeps cleanup
```

src\/support\/git\.rs

Extend

```text
seed_repository gains the starter .kiln/workflows/ci.toml path
```

resources\/js\/components\/command\_palette\.tsx

Extend

```text
create-a-repository destination becomes /repositories/new
```

tests\/repositories\.rs

Extend

```text
create without commands, new page renders, import through the new page, failure cleanup
```

tests\/e2e\/core\-loop\.mjs

Extend

```text
browser E2E creates the repository from /repositories/new
```

tests\/repositories\.rs

#### Verification

```text
cargo test --test repositories
node tests/e2e/core-loop.mjs
```

#### Supports

tests\/common\/mod\.rs

tests\/e2e\/core\-loop\.mjs

None.

None.

#### Public oracle

```text
GET /repositories/new as a signed-in user; then POST /repositories with name, description, starter_ci on (no commands field); then POST /repositories with name + import_url
```

```text
the page renders Create and Import sections with no commands or mirror fields advertised; create redirects to /repositories/{id} with a trunk commit holding README.md and .kiln/workflows/ci.toml; import clones, configures, and records repository.imported; a failed create or import returns 409 and leaves no row and no directory; the palette and all New repository links point to /repositories/new
```

```text
a create succeeds without a trunk commit or without the starter ci.toml when starter_ci is on, the form sends or advertises commands, or a failed create leaves a row or directory behind
```

##### Promises

P1

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

src\/http\/handlers\/dashboard\.rs

Extend

```text
drop the journey query/prop; add open-change counts, latest check state per open CR, notification target links
```

resources\/js\/pages\/Dashboard\.tsx

Extend

```text
body replaced with heading + New repository action, open CRs, repositories, notifications; journey section and inline create form removed
```

tests\/dashboard\.rs

Create

```text
feature tests asserting Dashboard props/order and the absent journey prop
```

tests\/dashboard\.rs

#### Verification

```text
cargo test --test dashboard
npm run types:check
```

#### Supports

tests\/common\/mod\.rs

tests\/notifications\.rs

None.

None.

#### Public oracle

```text
GET / as a signed-in user who owns or is a member of repositories holding an open change request with a build and an unread notification
```

```text
the Dashboard renders heading + one primary New repository action, the three-step-loop empty state for a new user, open change requests with title/repository/branch/state/latest check state/link, repositories with name/description/open-change count/link, and unread notifications with target links; the props payload has no journey prop
```

```text
a journey prop or journey feed is present, a section is missing or out of order, or an open change request lacks its latest check state
```

##### Promises

P2

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
