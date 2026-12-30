# Architecture brief: history

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
History is a dedicated route GET /repositories/{repository}/history handled by a new history::index rendering the Inertia page Repositories/History; the repository tabs gain a History entry linking to it. URL state (kind group, actor, page) lives in query parameters, so every view is deep-linkable.
```

#### D2

```text
The shared label map lives on the JourneyEvent model as label(kind), group(kind) and GROUPS (kind groups: changes, runs, issues, agents, reviews, deploys, admin); the handler serializes each row's label and group plus the group list and actor list as props, and the frontend renders from props only — one map, no duplicate table in TS.
```

### Constraints

#### K1

```text
history::index authorizes RepositoryPolicy::view, exactly matching the repository page. No secret value may appear in any journey summary: environment events record the environment name and variable count only.
```

### Reuse

None.

### Impact

None.

### Agreement

None.

### Not applicable

None.

### Boundaries

None.

### Observations

None.

### Equality

None.

### Constructors

None.

### Laws

None.

### Refuted

None.

### Claims

None.

### States

None.

### Models

None.

### Closure

None.

### Risks

None.

### Architectural tests

#### T1

```text
History visibility equals repository view permission
```

tests\/history\.rs

```text
cargo test --test history -- --test-threads=1
```

### Contract tests

None.

## Slices

### S1

#### Targets

src\/http\/handlers\/history\.rs

Create

None.

resources\/js\/pages\/Repositories\/History\.tsx

Create

None.

resources\/js\/components\/repository\_tabs\.tsx

Create

None.

tests\/history\.rs

Create

None.

src\/http\/handlers\/mod\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

src\/models\/journey\_event\.rs

Extend

None.

resources\/js\/pages\/Builds\/Show\.tsx

Extend

None.

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/history\.rs

#### Verification

```text
cargo test --test history -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /repositories/{id}/history with optional ?kind=<group>&actor=<id|system>&page=<n> as the signed-in viewer
```

```text
200 page with the repository's journey events newest-first, 50 per page, each row labeled with actor (or 'system'), timestamp and target links; kind/actor filters and page reflected in the URL; empty state when nothing matches
```

```text
rows missing labels/links/actor, filters or pagination ignored, a non-viewer seeing the page, or events from other repositories leaking in
```

##### Promises

P1

P3

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

pub async fn view

src\/models\/repository\.rs\:34

Reuse

```text
History visibility must equal repository-page visibility; the policy already encodes owner-or-member.
```

export function Tabs

resources\/js\/components\/tabs\.tsx\:9

Reuse

```text
URL-backed tab list with keyboard navigation is reused via a shared repository_tabs component wrapping it.
```

pub mod

src\/http\/handlers\/mod\.rs\:1

Extend

```text
The new history handler module is registered in the existing handler registry.
```

pub fn routes

src\/routes\/web\.rs\:12

Extend

```text
One authenticated GET route is added to the existing route table.
```

pub struct JourneyEvent

src\/models\/journey\_event\.rs\:9

Extend

```text
The model gains the shared label/group map and the issue relation.
```

export default function

resources\/js\/pages\/Builds\/Show\.tsx\:153

Extend

```text
The run page links to the repository history.
```

export default function

resources\/js\/pages\/ChangeRequests\/Show\.tsx\:121

Extend

```text
The change page links to the repository history.
```

pub async fn index

src\/http\/handlers\/history\.rs\:21

CreateNew

```text
Created by this slice as the history page surface; the oracle tests/history.rs covers it.
```

export default function History

resources\/js\/pages\/Repositories\/History\.tsx\:52

CreateNew

```text
Created by this slice as the history page surface; the oracle tests/history.rs covers it.
```

export function RepositoryTabs

resources\/js\/components\/repository\_tabs\.tsx\:18

CreateNew

```text
Created by this slice as the history page surface; the oracle tests/history.rs covers it.
```

async fn the\_history\_page\_renders\_events\_with\_labels\_actors\_and\_target\_links

tests\/history\.rs\:17

CreateNew

```text
Created by this slice as the history page surface; the oracle tests/history.rs covers it.
```

const PAGE\_TABS

resources\/js\/pages\/Repositories\/Show\.tsx\:98

Extend

```text
The existing tab list gains the History entry via the shared repository_tabs component.
```

##### Impact

Route

src\/routes\/web\.rs

Changed

```text
One authenticated GET route added for /repositories/{repository}/history; no existing route touched.
```

Code

src\/http\/handlers\/history\.rs

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

src\/http\/handlers\/mod\.rs

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

src\/routes\/web\.rs

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

src\/models\/journey\_event\.rs

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

resources\/js\/pages\/Repositories\/History\.tsx

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

resources\/js\/components\/repository\_tabs\.tsx

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

resources\/js\/pages\/Repositories\/Show\.tsx

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

resources\/js\/pages\/Builds\/Show\.tsx

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

Code

tests\/history\.rs

Changed

```text
Created or extended for the history page: route, handler, label map, page, shared tabs, tab links and a history link on run/change pages; tests/history.rs is the oracle.
```

##### Agreement

Inertia props from history\:\:index\: repository\, events\[\{id\,kind\,label\,group\,summary\,actor\,created\_at\,target links\}\]\, kind\_groups\, actors\, filters\{kind\,actor\}\, page\, per\_page\, total\_pages

src\/http\/handlers\/history\.rs \-\> resources\/js\/pages\/Repositories\/History\.tsx

Producer

Migrated

```text
Handler serializes rows with the model's label map; the page renders props only, keeping one label source.
```

##### Not applicable

prefactoring

```text
No behavior is moved before the change; the label map is added as new code on the model, existing record_journey calls keep working and gain only an issue argument.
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

###### T2

```text
The history page renders exactly the rows the handler serializes, with labels from the shared map and target links
```

Inertia props events\[\] \-\> Repositories\/History rows

src\/http\/handlers\/history\.rs

resources\/js\/pages\/Repositories\/History\.tsx

```text
Feature tests assert the page HTML contains label, summary, actor, timestamp and /change-requests|/builds|/issues|/agent-runs links
```

tests\/history\.rs

```text
cargo test --test history -- --test-threads=1
```

### S2

#### Targets

database\/migrations\/2026\_12\_12\_000001\_add\_issue\_id\_to\_journey\_events\.rs

Create

None.

src\/actions\/record\_journey\.rs

Extend

None.

src\/http\/handlers\/members\.rs

Extend

None.

src\/http\/handlers\/environments\.rs

Extend

None.

src\/http\/handlers\/mirrors\.rs

Extend

None.

src\/http\/handlers\/mirror\_syncs\.rs

Extend

None.

src\/http\/handlers\/issues\.rs

Extend

None.

src\/http\/handlers\/issue\_comments\.rs

Extend

None.

src\/http\/handlers\/repositories\.rs

Extend

None.

src\/workflows\/sync\_mirror\.rs

Extend

None.

src\/workflows\/build\_pipeline\.rs

Extend

None.

tests\/history\.rs

#### Verification

```text
cargo test --test history -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
repo-scoped actions as their actors: POST /repositories, /members, /members/delete, /mirrors, /mirror-syncs, /environments, /issues, /issues/{id}/comments, deploy approval; SyncMirror push failure; deploy recording
```

```text
each action appends a journey event with the promised kind; environment summaries carry name and variable count only; issue events carry issue_id
```

```text
an action completes with no event, an event of the wrong kind, or a secret value present in any summary
```

##### Promises

P2

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

```text
Environment (secret) events record only the environment name and the number of variables; the summary is built before any value can reach it and tests assert a known secret value never appears.
```

##### Reuse

pub async fn store

src\/http\/handlers\/members\.rs\:17

Extend

```text
The action appends its journey event at the existing store site; no behavior moves.
```

pub async fn store

src\/http\/handlers\/environments\.rs\:54

Extend

```text
The action appends its journey event at the existing store site; no behavior moves.
```

pub async fn store

src\/http\/handlers\/mirrors\.rs\:18

Extend

```text
The action appends its journey event at the existing store site; no behavior moves.
```

pub async fn store

src\/http\/handlers\/mirror\_syncs\.rs\:8

Extend

```text
The action appends its journey event at the existing store site; no behavior moves.
```

pub async fn store

src\/http\/handlers\/issues\.rs\:48

Extend

```text
The action appends its journey event at the existing store site; no behavior moves.
```

pub async fn store

src\/http\/handlers\/issue\_comments\.rs\:15

Extend

```text
The action appends its journey event at the existing store site; no behavior moves.
```

pub async fn store

src\/http\/handlers\/repositories\.rs\:36

Extend

```text
The action appends its journey event at the existing store site; no behavior moves.
```

pub struct SyncMirror

src\/workflows\/sync\_mirror\.rs\:13

Extend

```text
A failed push appends mirror.sync_failed with the error, never the token.
```

async fn record\_deployment

src\/workflows\/build\_pipeline\.rs\:367

Extend

```text
record_deployment appends deployment.created linked to the build, actor = approver.
```

pub async fn migrate

database\/migrations\/2026\_12\_12\_000001\_add\_issue\_id\_to\_journey\_events\.rs\:3

CreateNew

```text
Forward-only migration adding the nullable issue_id column the issue links need.
```

pub async fn record\_journey

src\/actions\/record\_journey\.rs\:20

Reuse

```text
The existing append-only journey action is reused; record_event adds the issue target without changing existing call sites.
```

##### Impact

Signature

src\/actions\/record\_journey\.rs

Changed

```text
record_journey gains an Option<&Issue> parameter; every call site is updated mechanically to pass None except issue actions, which pass the issue.
```

Code

database\/migrations\/2026\_12\_12\_000001\_add\_issue\_id\_to\_journey\_events\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/actions\/record\_journey\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/http\/handlers\/members\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/http\/handlers\/environments\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/http\/handlers\/mirrors\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/http\/handlers\/mirror\_syncs\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/http\/handlers\/issues\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/http\/handlers\/issue\_comments\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/http\/handlers\/repositories\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/workflows\/sync\_mirror\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

src\/workflows\/build\_pipeline\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

Code

tests\/history\.rs

Changed

```text
Extended to append the missing journey events (and the issue_id target); existing behavior unchanged.
```

##### Agreement

journey\_events gains a nullable issue\_id FK \(null\_on\_delete\)\; issue\.\* events carry it so history rows link to \/issues\/\{id\}

migration \+ src\/models\/journey\_event\.rs \-\> src\/http\/handlers\/history\.rs

Producer

Migrated

```text
The link target for issue events needs the column; the handler serializes it as the issue link.
```

##### Not applicable

prefactoring

```text
Events are appended at the action sites; no existing behavior moves, so no before-move evidence is needed.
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

###### T3

```text
Actions emit journey events with the promised kinds and no secret values in summaries
```

handlers\/workflows \-\> record\_journey \-\> journey\_events rows

src\/actions\/record\_journey\.rs and call sites

src\/http\/handlers\/history\.rs

```text
Feature tests assert event kinds per action and that a planted secret value never appears in any summary
```

tests\/history\.rs

```text
cargo test --test history -- --test-threads=1
```

## ADRs

None.
