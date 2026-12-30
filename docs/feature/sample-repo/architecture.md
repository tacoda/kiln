# Architecture brief: sample\-repo

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Driving port: POST /sample-repository (authenticated Inertia post) in a new focused handler src/http/handlers/sample_repository.rs delegating to a new action src/actions/sample_repository.rs; route added in src/routes/web.rs. Paradigm object_oriented, matching the other web features (models + policies + handlers + actions).
```

#### D2

```text
Idempotency: the action first finds the user's existing sample repository (Repository::is_sample, names sample, sample-N); a second click reuses it and redirects to its latest build, starting a manual run only when none exists. New names are the first free candidate in sample, sample-2, sample-3, ... under the global unique(Repository::name) constraint; creation runs under the existing REPOSITORY_CREATION mutex (src/support/git.rs:38) so concurrent clicks serialize.
```

#### D3

```text
Seed content is fixed constants owned by the sample action: README.md explaining what to try, notes/hello.txt, and .kiln/workflows/hello.toml with on = [manual, push], one parallel pair (greet, check-readme) and one needs edge (summarize needs both); steps use only shell builtins present in the runtime (sh -c echo, test -f): no uses: agent steps, no network, no installs, no LLM.
```

#### D4

```text
Firing reuses the existing manual-run path: crate::jobs::start_runs(repository.id, default_branch, head_sha, manual, None, Some(.kiln/workflows/hello.toml), force=true) (src/jobs/after_push.rs:90), then redirect to builds::show with the new build id so the user lands on the live run page.
```

#### D5

```text
Ordering: support::create_repository, then seed, then support::install_default_branch_hook last, because the pre-receive hook refuses direct pushes to the default branch (src/support/git.rs:95); repositories::store uses the same order.
```

#### D6

```text
Failure cleanup mirrors repositories::store: on any seeding error remove the repository directory, delete the row, and return support::refused (409) whose message the Error page and shared error props render inline next to the originating page.
```

#### D7

```text
Checklist dismissal persists only in browser localStorage (key kiln:sample-checklist); no database migration, no user field; the checklist is non-blocking and renders only for sample repositories.
```

#### D8

```text
Sample-name rule owner: Repository::is_sample (src/models/repository.rs) decides whether a name is a sample name (sample or sample-<digits>); the action, dashboard, repositories::show and builds::show all read it, so one module owns the rule.
```

#### D9

```text
Formal verification: not applicable at size M; no new temporal or fairness law is introduced. Idempotency is excluded by the unique constraint plus creation mutex and observed by finite feature tests. Diagnostic: Jev/typesafe is unavailable in this environment (no connector present), so no Jev-backed semantic judgments were made; all code facts come from code-fact textsearch (noisy, live-source) plus direct file reads.
```

#### D10

```text
No broad property test: no PBT crate is declared in Cargo.toml and every sample-repo law has a closed finite domain (fixed seed constants, two-click idempotency, name choice over small candidate sets), so laws use native finite examples at the smallest falsifying boundary (pure functions and the HTTP port), per nw-property-based-testing closed-domain rule.
```

### Constraints

#### K1

```text
The sample workflow runs only shell commands that exist in the runtime image (sh -c with echo, test); no uses: agent steps, no Person gates, no network, no package installs, no LLM provider (out of scope).
```

#### K2

```text
Repository names match \A[\w.-]+\z and are globally unique (unique(Repository::name) in NewRepository); sample names are sample, sample-N.
```

#### K3

```text
The sample run fires on the default branch through the existing pipeline (trigger manual or push) and must pass in seconds; runner limits and the 30-minute step timeout are unchanged.
```

#### K4

```text
Clicking twice creates no duplicate repository; a seeding failure removes the repository row and directory and reports inline (409 refusal with a person-actionable reason).
```

#### K5

```text
Empty states and the guided checklist never block: dismissible, localStorage-only persistence, clear next action on Dashboard, repository and change-request pages, no push-only instructions.
```

#### K6

```text
Out of scope: interactive tour libraries, sample agent/LLM runs, demo deployments. Test budget: the new tests stay inside the default CI suite share (300 s total).
```

### Reuse

start\_runs

src\/jobs\/after\_push\.rs\:90

Reuse

```text
The manual firing path already validates branch/sha, parses the workflow, creates the Build with force and starts the concurrency slot; the sample action calls it exactly as workflow_runs::store does (src/http/handlers/workflow_runs.rs:95).
```

create\_repository

src\/support\/git\.rs\:38

Reuse

```text
Bare-repo creation, the default-branch hook install and storage paths are the existing git adapter (create_repository at :38, install_default_branch_hook at :95, repository_dir); the sample action composes them in the same order as repositories::store.
```

refused

src\/support\/refusal\.rs\:16

Reuse

```text
The 409 refusal with a person-actionable message is the app's existing inline error report.
```

record\_journey

src\/actions\/record\_journey\.rs\:20

Reuse

```text
sample.created and sample.run_started land in the journey log and notifications like repository.created does.
```

parse

src\/workflows\/definition\.rs\:30

Reuse

```text
definition::parse (parse at :30) owns the workflow format; hello.toml is parsed at seed time (fail fast on the constant) and again by the pipeline at fire time.
```

EmptyState

resources\/js\/components\/empty\_state\.tsx\:7

Reuse

```text
S2 empty states reuse the existing EmptyState component; the sample action button is added inside it.
```

destinations

resources\/js\/components\/command\_palette\.tsx\:56

Extend

```text
The palette destination list gains an action entry that POSTs /sample-repository; navigation destinations stay unchanged.
```

seed\_repository

tests\/common\/mod\.rs\:10

Reuse

```text
Test fixtures reuse the existing seeding helper; the new tests add a sample-specific fixture beside it.
```

### Impact

file

src\/routes\/web\.rs

Changed

```text
Adds the POST /sample-repository route inside the Authenticate group.
```

file

src\/support\/git\.rs

Changed

```text
Adds seed_sample_repository and extracts the shared commit-files-to-default-branch helper used by seed_repository (behavior unchanged, see S1 prefactoring).
```

file

src\/models\/repository\.rs

Changed

```text
Adds Repository::is_sample, the single owner of the sample-name rule.
```

file

src\/http\/handlers\/dashboard\.rs\, src\/http\/handlers\/repositories\.rs\, src\/http\/handlers\/builds\.rs

Changed

```text
Show handlers pass additive is_sample / sample props for the empty states and checklist (S2).
```

file

resources\/js\/pages\/Dashboard\.tsx\, resources\/js\/pages\/Repositories\/Show\.tsx\, resources\/js\/pages\/ChangeRequests\/Index\.tsx\, resources\/js\/pages\/Builds\/Show\.tsx\, resources\/js\/components\/command\_palette\.tsx

Changed

```text
S2 UI: sample action in empty states and palette, guided checklist on run/repo/dashboard.
```

file

src\/http\/middleware\/handle\_inertia\_requests\.rs

Changed

```text
Palette props gain a sample-action entry (additive).
```

schema

database\/migrations

UnchangedCompatible

```text
No migration: checklist dismissal lives in localStorage; sample repos are ordinary Repository rows.
```

### Agreement

Repository\.name global uniqueness and \\A\[\\w\.\-\]\+\\z form \(unique\(Repository\:\:name\)\)

src\/http\/handlers\/repositories\.rs\:20

Producer

UnchangedCompatible

```text
The sample action is a new producer in the same namespace; it generates sample/sample-N names and respects the same constraint; validation is unchanged.
```

Repository\.name global uniqueness and form

src\/http\/handlers\/dashboard\.rs \(repository list\)\, src\/http\/middleware\/handle\_inertia\_requests\.rs \(palette\)

Consumer

UnchangedCompatible

```text
Lists and palette render names opaquely; no consumer branches on the sample namespace except Repository::is_sample, which owns the rule.
```

Inertia shared props \(auth\, palette\, errors\)

src\/http\/middleware\/handle\_inertia\_requests\.rs\:18

Producer

UnchangedCompatible

```text
Only additive: palette gains a sample-action entry; no existing prop changes shape.
```

Page props of Dashboard \/ Repositories\/Show \/ Builds\/Show

resources\/js\/pages\/Dashboard\.tsx

Consumer

UnchangedCompatible

```text
Additive optional is_sample / sample props; pages read them only for the checklist and empty states.
```

### Not applicable

architectural_tests

```text
The change adds no new dependency direction, layer, or boundary law: handlers -> actions -> support is already enforced by compilation and the existing suite (cargo test, clippy). The existing general laws are unchanged and not violated by an additive route/handler/action; no costly uncovered boundary is introduced, so no new guard row is needed.
```

### Boundaries

```text
POST /sample-repository (Inertia form post, authenticated user) plus read-only page props on Dashboard/Repositories/Show/Builds/Show
```

#### Driven ports

```text
git adapter src/support/git.rs
```

```text
queue adapter BuildPipeline via crate::jobs::start_runs (src/jobs/after_push.rs:90)
```

```text
database models Repository/Build/JourneyEvent
```

```text
http handlers -> actions -> support/workflows; all effects confined to support adapters and the queue; React pages read props only
```

#### Failures

##### B1

```text
Any seeding step fails (clone, write, git add/commit, git push)
```

Refusal

```text
409 response whose message names the failed step; Repository row count for the user unchanged and the git directory absent (O1, O2)
```

##### B2

```text
.kiln/workflows/hello.toml is missing or unparseable at fire time (user deleted or broke it)
```

Refusal

```text
start_runs returns refused, or the run fails loudly with the file named (existing exists_run/fail_build behavior in src/jobs/after_push.rs); no silent pass
```

##### B3

```text
The existing sample repository is archived between clicks
```

Refusal

```text
repository.ensure_writable refuses the run start with the archived message; the repo is reused without a new run
```

### Observations

```text
POST /sample-repository responds 303 redirect to /builds/{id} on success, or 409 with a refusal message on seeding failure
```

http response status \+ location \/ error message

```text
which internal step failed beyond the message text
```

```text
After one click: exactly one Repository row owned by the user with a sample name; the default-branch tree holds README.md, notes/hello.txt, .kiln/workflows/hello.toml; one Build row with trigger manual and workflow_path .kiln/workflows/hello.toml
```

db rows \+ git ls\-tree

```text
commit sha identity and byte content beyond equality with the seed constants
```

```text
After the queue advances the build, BuildStatus is Succeeded and every BuildStep (greet, check-readme, summarize) is Succeeded
```

Build\/BuildStep rows

```text
wall-clock duration and intra-wave parallelism; only final statuses and the needs wave order are observed
```

```text
A second POST adds no Repository row and redirects to the existing latest build of the sample repository
```

db row counts \+ redirect location

```text
whether the first click's build is still running or already finished
```

### Equality

same user\, sample\-name lookup by Repository\:\:is\_sample

```text
Two clicks are equal iff they resolve to the same Repository id; the second click creates no new Repository and no new Build when a hello.toml build exists at the default-branch head
```

### Constructors

create\_sample

create\_sample\(user\: \&User\) \-\> laravel\:\:Result\<\(Repository\, Option\<Build\>\)\>  \(src\/actions\/sample\_repository\.rs\)

sample\_name

sample\_name\(taken\: \&std\:\:collections\:\:HashSet\<String\>\) \-\> String  \/\/ first free of sample\, sample\-2\, sample\-3\, \.\.\.

SAMPLE\_FILES

const SAMPLE\_FILES\: \&\[\(\&str\, \&str\)\] \= \[\(README\.md\, \.\.\)\, \(notes\/hello\.txt\, \.\.\)\, \(\.kiln\/workflows\/hello\.toml\, \.\.\)\]  \(src\/actions\/sample\_repository\.rs\)

### Laws

#### L1

```text
A user owns at most one sample repository (idempotency): after any number of POST /sample-repository calls there is exactly one Repository row with user_id = user and is_sample(name)
```

Invariant

Domain

src\/actions\/sample\_repository\.rs

##### Treatment

Finite

###### Cases

```text
two sequential POSTs
```

```text
two concurrent POSTs serialized by REPOSITORY_CREATION + unique(Repository::name)
```

```text
Closed finite domain: the public HTTP port is the smallest falsifying boundary; feature test asserts the row count stays 1.
```

##### Evidence

None.

#### L2

```text
The seeded default-branch tree is exactly {README.md, notes/hello.txt, .kiln/workflows/hello.toml} with byte-equal content to SAMPLE_FILES
```

Invariant

Adapter

src\/support\/git\.rs

##### Treatment

Finite

###### Cases

```text
git ls-tree -r --name-only <default> after seeding
```

```text
Fixed constant inputs; a finite tree comparison falsifies any drift.
```

##### Evidence

None.

#### L3

```text
hello.toml parses via definition::parse, declares the manual trigger, has two root jobs (one parallel wave) and one job whose needs cover both roots
```

Invariant

Domain

src\/workflows\/definition\.rs

##### Treatment

Finite

###### Cases

```text
definition::parse(.kiln/workflows/hello.toml, SAMPLE hello) then manual() and job/needs inspection
```

```text
The workflow text is a fixed constant; finite assertions on the parsed structure falsify any edit.
```

##### Evidence

None.

#### L4

```text
sample_name(taken) never returns a name in taken and returns the first free candidate in the order sample, sample-2, sample-3, ...
```

Algebraic

Domain

src\/actions\/sample\_repository\.rs

##### Treatment

Finite

###### Cases

```text
taken = {}, {sample}, {sample, sample-2}, {sample-2} (gap case), {other}
```

```text
Pure function over name sets; the closed candidate sequence makes exhaustive small examples adequate. No PBT crate is declared, so no broad generator is designed; the unit boundary is the smallest falsifying one.
```

##### Evidence

None.

### Refuted

None.

### Claims

#### C1

```text
Every generated sample repository name matches \A[\w.-]+\z and is unique in the repositories table
```

```text
A malformed or duplicate name would be rejected by validation/the unique constraint and break creation, or collide with another user's repository
```

src\/actions\/sample\_repository\.rs

```text
candidate names generated by sample_name: sample, sample-N (lowercase letters and digits plus dash)
```

sample\_name

Repository create in create\_sample\; dashboard list\; command palette

```text
The repository page and palette render the created name; POST /repositories validation unchanged
```

```text
A user can still hand-create a repository named sample via POST /repositories; the only effect is that the checklist renders for it (cosmetic, non-blocking). No public raw constructor bypasses sample_name.
```

### States

Admitted

```text
A user-owned repository whose name is_sample (sample, sample-N) with a seeded default branch and a manual Build on .kiln/workflows/hello.toml
```

src\/actions\/sample\_repository\.rs

Excluded

```text
Two sample repositories for one user; a Repository row or git directory surviving a handled seeding failure; new runs on an archived sample repository (ensure_writable refuses)
```

src\/actions\/sample\_repository\.rs

Unknown

```text
An orphaned Repository row plus git directory when the process is killed between row creation and cleanup; not reachable through the public port, owned by host ops/retention
```

host operations \/ src\/jobs\/retention\.rs

### Models

None.

### Closure

```text
sample creation safety
```

Safety

Pass

DesignedNotBuilt

```text
Invalid sample states are excluded by construction: sample_name generates only \w[-\w]* names, unique(Repository::name) plus the creation mutex exclude duplicates, and every refusal path runs before any write is visible (decisions 2, 5, 7; claim 1; states)
```

##### Evidence

None.

```text
sample creation inhabitation
```

Inhabitation

Pass

DesignedNotBuilt

```text
A fresh authenticated user can construct the value through the public POST: create_sample has a total path from admitted input (the user) to a public observation (redirect to /builds/{id}, O1/O2); no unseeded cycle
```

##### Evidence

None.

```text
public reachability of the passing run
```

PublicReachability

Pass

DesignedNotBuilt

```text
POST /sample-repository -> create_sample -> start_runs -> Build row -> redirect to builds::show is a public driving port; the run page is the public observation (boundaries; O1-O3)
```

##### Evidence

None.

```text
run liveness
```

Liveness

Pass

DesignedNotBuilt

```text
A queued build is advanced by the existing queue worker via start_if_free -> BuildPipeline (src/jobs/after_push.rs:108, existing tests in tests/workflows.rs); no new fairness assumption is introduced, so the existing liveness evidence carries
```

##### Evidence

None.

### Risks

#### Y1

Stressor

```text
Two concurrent POST /sample-repository clicks (double-click or two tabs)
```

```text
At most one sample repository per user
```

```text
The second request waits on the REPOSITORY_CREATION mutex, then finds the existing sample and redirects to it
```

```text
Duplicate sample repositories or duplicate builds at the same head
```

```text
None when the unique(Repository::name) constraint holds; a unique-violation race retries with the next suffix
```

src\/actions\/sample\_repository\.rs

#### Y2

Stressor

```text
A git step (clone/write/commit/push) fails during seeding
```

```text
No half-seeded repository is visible or reusable
```

```text
409 refusal naming the failed step; directory removed and row deleted
```

```text
A row or directory left behind on handled errors
```

```text
Process kill between row creation and cleanup leaves an orphan (single point of failure: the request process itself); owner host ops/retention, not reachable via the public port
```

src\/actions\/sample\_repository\.rs

#### Y3

Stressor

```text
The name sample (or sample-N) is already taken by another user
```

```text
Global name uniqueness
```

```text
sample_name picks the next free candidate
```

```text
Overwriting or colliding with the existing row
```

```text
None
```

src\/actions\/sample\_repository\.rs

#### Y4

Bypass

```text
Direct POST /repositories with name sample (skipping the sample action)
```

```text
Creation validation and uniqueness still apply
```

```text
A user-owned repo named sample renders the guided checklist for itself
```

```text
No privilege, no run, no seed content is gained
```

```text
Cosmetic checklist visibility on a hand-made repo; dismissible
```

src\/http\/handlers\/repositories\.rs

#### Y5

SinglePointOfFailure

```text
The run depends on the queue worker advancing BuildPipeline; a single POST handler is the only sample entry
```

```text
The build is recorded Queued immediately and the run page shows it live
```

```text
The user watches the run advance as the existing worker picks it up
```

```text
The sample action must never bypass the queue or fake a pass
```

```text
If no worker runs, the build stays Queued (existing platform behavior, owner: queue infrastructure)
```

src\/jobs\/after\_push\.rs

### Architectural tests

None.

### Contract tests

None.

## Slices

### S1

#### Targets

src\/actions\/sample\_repository\.rs

Create

```text
Owns create_sample, sample_name, SAMPLE_FILES and the hello.toml constant; the single writer of sample repositories and runs.
```

src\/http\/handlers\/sample\_repository\.rs

Create

```text
Focused handler for POST /sample-repository; authorizes the user and redirects to the build.
```

src\/routes\/web\.rs

Extend

```text
Registers POST /sample-repository inside the Authenticate group.
```

src\/http\/handlers\/mod\.rs

Extend

```text
Exports the new handler module.
```

src\/support\/git\.rs

Extend

```text
Adds seed_sample_repository; extracts the shared commit-files helper (prefactoring).
```

src\/models\/repository\.rs

Extend

```text
Adds is_sample, the sample-name rule owner read by the action and the S2 handlers.
```

tests\/sample\_repository\.rs

Create

```text
Feature tests: creation+run, passing run with real shell, idempotency, cleanup on failure.
```

tests\/e2e\/sample\-repo\.mjs

Create

```text
E2E sample journey: register, one click, watch the passing run.
```

tests\/sample\_repository\.rs

#### Verification

```text
cargo test sample_repository
cargo test repositories workflows builds
node tests/e2e/sample-repo.mjs
```

#### Supports

tests\/common\/mod\.rs

tests\/e2e\/sample\-repo\.mjs

None.

None.

#### Public oracle

```text
A fresh authenticated user POSTs /sample-repository
```

```text
303 redirect to /builds/{id}; O2 holds (one sample Repository row, seeded tree, one manual Build on hello.toml); after the queue advances, O3 holds (Succeeded with all steps Succeeded)
```

```text
A second POST adds no Repository row and redirects to the existing latest build (O4); with git push faked to fail the response is 409, the row count is unchanged and the repository directory is gone
```

##### Promises

P1

#### Prefactoring

```text
Extract commit_files_to_default_branch(repository_id, files) in src/support/git.rs from seed_repository's clone/write/add/commit/push skeleton (L1 extract); seed_sample_repository calls it with SAMPLE_FILES. Behavior unchanged; follow-up change: the sample seeder and any future seeder share one commit path.
```

```text
seed_repository output is byte-identical: same README/workflow rendering, same commit message, same push to the default branch
```

tests\/repositories\.rs \(create seeds a trunk commit with README and starter \.kiln\/workflows\/ci\.toml\; starter\-off seeds only the README\; failed push cleans up\)

##### Verification

```text
cargo test repositories
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

seed\_repository

src\/support\/git\.rs\:144

Extend

```text
seed_repository's clone/write/add/commit/push skeleton becomes a shared commit_files_to_default_branch helper; the new seed_sample_repository reuses it with SAMPLE_FILES, so both seeders commit through one owner. CREATE_NEW rejected: a second commit path would duplicate the git adapter's rule.
```

start\_runs

src\/jobs\/after\_push\.rs\:90

Reuse

```text
S1 fires the run through the existing manual path with only_path = .kiln/workflows/hello.toml and force = true, exactly like workflow_runs::store; no new firing code.
```

##### Impact

file

src\/support\/git\.rs

Changed

```text
New seeder plus extracted helper; seed_repository behavior preserved by the existing tests/repositories.rs oracle (see prefactoring).
```

file

src\/routes\/web\.rs

Changed

```text
One additive route; no existing route changes.
```

##### Agreement

\.kiln\/workflows\/hello\.toml \(workflow file format owned by definition\:\:parse\)

src\/workflows\/definition\.rs\:30

Producer

UnchangedCompatible

```text
The sample seeder produces a file in the existing format; the constant is parsed at seed time so a format drift fails the action, not the user's run.
```

\.kiln\/workflows\/hello\.toml at the default\-branch head

src\/jobs\/after\_push\.rs\:108

Consumer

UnchangedCompatible

```text
start_runs/launch_build read the file from git and parse it with the same parser; no format change, consumers unchanged.
```

##### Not applicable

None.

##### Boundaries

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

None.

##### Contract tests

###### T1

```text
The seeded hello.toml is consumed by the real run pipeline and the run passes with real shell commands (fake queue/advance), without network, installs, or LLM
```

\.kiln\/workflows\/hello\.toml at the default\-branch head

src\/actions\/sample\_repository\.rs

crate\:\:jobs\:\:start\_runs \/ BuildPipeline \(src\/jobs\/after\_push\.rs\:108\, src\/workflows\/build\_pipeline\.rs\:45\)

```text
O3: after advancing the queue the Build and all three job steps are Succeeded
```

tests\/sample\_repository\.rs

```text
cargo test sample_repository
```

### S2

#### Targets

resources\/js\/components\/sample\_checklist\.tsx

Create

```text
The dismissible 3-step checklist (open a change request, edit and commit in the browser, land on passing evidence) with links and localStorage dismissal; no existing component owns a checklist (verified in resources/js/components).
```

resources\/js\/pages\/Dashboard\.tsx

Extend

```text
First-run empty state gains the Try a sample repository action (POST) beside New repository, plus the checklist when a sample repo exists.
```

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

```text
Runs/workflows/CR empty states gain the sample action and the checklist when the repository is_sample.
```

resources\/js\/pages\/ChangeRequests\/Index\.tsx

Extend

```text
Gains an empty state with the next action (open a change request) and the sample action; today it renders a bare list with no empty state.
```

resources\/js\/pages\/Builds\/Show\.tsx

Extend

```text
Shows the checklist on a sample repo's run page, linking to open a CR, edit+commit in the browser, and land.
```

resources\/js\/components\/command\_palette\.tsx

Extend

```text
Adds an action destination (not just navigation) that POSTs /sample-repository via router.post.
```

src\/http\/middleware\/handle\_inertia\_requests\.rs

Extend

```text
Palette props carry the sample-action entry (additive).
```

src\/http\/handlers\/dashboard\.rs\, src\/http\/handlers\/repositories\.rs\, src\/http\/handlers\/builds\.rs

Extend

```text
Pass additive is_sample / sample props computed via Repository::is_sample.
```

tests\/e2e\/sample\-onboarding\.mjs

Create

```text
E2E for the onboarding path: empty states, sample action from palette, checklist links and dismissal.
```

tests\/e2e\/sample\-onboarding\.mjs

#### Verification

```text
npm run types:check
npm run check
node tests/e2e/sample-onboarding.mjs
```

#### Supports

tests\/dashboard\.rs

tests\/navigation\.rs

None.

None.

#### Public oracle

```text
A fresh user opens / (and the repository and change-request pages) with no repositories; after running the sample, the run page and dashboard show the checklist; the palette offers the sample action
```

```text
Empty states show a clear next action plus Try a sample repository (POST /sample-repository); after the sample, a dismissible checklist links 1) open a change request, 2) edit and commit in the browser (/change-requests/{id}/files), 3) land on passing evidence (/change-requests/{id})
```

```text
Dismissal persists across reload via localStorage and never blocks rendering; non-sample repositories never show the checklist; the palette entry POSTs and lands on the run page
```

##### Promises

P2

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

EmptyState

resources\/js\/components\/empty\_state\.tsx\:7

Reuse

```text
All new/extended empty states render through the existing EmptyState component with the sample action as a child.
```

ensure\_writable

src\/models\/repository\.rs\:35

Extend

```text
The Repository model is extended with is_sample beside ensure_writable; handlers read the model-owned rule via props and never re-derive the name pattern in TS.
```

sample\_checklist

resources\/js\/components\/sample\_checklist\.tsx

CreateNew

```text
No existing component owns a dismissible checklist; the palette, pages and EmptyState are distinct concerns, so a new single-component file is the owner.
```

##### Impact

file

resources\/js\/pages\/Dashboard\.tsx\, resources\/js\/pages\/Repositories\/Show\.tsx\, resources\/js\/pages\/ChangeRequests\/Index\.tsx\, resources\/js\/pages\/Builds\/Show\.tsx\, resources\/js\/components\/command\_palette\.tsx

Changed

```text
Additive UI only: sample action button, checklist mount, palette action entry; no existing element's behavior changes for non-sample repos.
```

##### Agreement

None.

##### Not applicable

contract_tests

```text
S2 touches no persisted or wire contract: page/palette props are additive and produced and consumed in the same deployable and commit, so the primary oracle (e2e) and npm run types:check cover it; the seeded-file contract test lives in S1.
```

prefactoring

```text
Each touched page file holds one default-export component and the palette one component; the new checklist is a new single-component file; no touched file holds several types, so no split/move applies.
```

##### Boundaries

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

###### L5

```text
The guided checklist renders only for sample repositories (is_sample prop), is dismissible, persists dismissal only in localStorage, and never blocks the page
```

Invariant

Application

resources\/js\/components\/sample\_checklist\.tsx

###### Treatment

Finite

###### Cases

```text
checklist visible on sample repo run/dashboard; dismissed state survives reload; absent on a non-sample repo
```

```text
Closed finite UI domain observed through the public pages; the e2e oracle falsifies blocking or persistence bugs.
```

###### Evidence

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

```text
onboarding UI safety
```

Safety

Pass

DesignedNotBuilt

```text
The checklist is read-only UI: it renders from props, dismissal writes only localStorage, and no dead end is introduced (every empty state carries a next action); P2 law is finite-tested by the e2e oracle
```

###### Evidence

None.

```text
onboarding UI public reachability
```

PublicReachability

Pass

DesignedNotBuilt

```text
Dashboard /, Repositories/Show, ChangeRequests/Index, Builds/Show and the command palette are public pages; the sample action is reachable from each empty state and from the palette (targets; boundaries)
```

###### Evidence

None.

##### Risks

None.

##### Architectural tests

None.

##### Contract tests

None.

## ADRs

- 001 One\-click sample repository — Proposed
