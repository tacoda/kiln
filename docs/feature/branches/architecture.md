# Architecture brief: branches

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Routes: GET /repositories/{repository}/branches/{*branch} for detail (wildcard param captures slash-containing names, percent-decoded), POST /repositories/{repository}/branches for create, DELETE /repositories/{repository}/branches/{*branch} for delete; the Branches list lives as a tab on Repositories/Show (?tab=branches) reading from repositories::show
```
Governed slices: S1, S2, S3, S4, S5

#### D2

```text
All git access stays in src/support/git.rs using Process::new arg arrays (never shell strings); new helpers: list_branches (for-each-ref), ahead/behind (rev-list --left-right --count), commits not in base (rev-list base..branch with author/date/subject), files at ref (ls-tree), diff vs base (merge-base..branch parsed by the existing diff parser generalized to a ref range), merge-base returning Option
```
Governed slices: S1, S2, S3, S4, S5

#### D3

```text
Branch-name validation implements git check-ref-format rules in Rust: reject empty, '@', control chars, space, '~', '^', ':', '?', '*', '[', backslash, '..', '@{', leading/trailing '/', trailing '.lock', leading '-', any component starting with '.'
```
Governed slices: S3

#### D4

```text
Delete guards: refuse default branch; refuse when an open ChangeRequest has head_branch = branch (409 telling the user to close/land first); count commits not merged into default and require confirm naming the count; remove an attached worktree on the branch; delete with lease via git update-ref -d refs/heads/<branch> <sha>; record journey events branch.created / branch.deleted
```
Governed slices: S4

#### D5

```text
Permissions: RepositoryPolicy::view gates list/detail; RepositoryPolicy::write gates create/delete and the open-CR action; can_write prop flows to the branches UI; read members get data but no action forms
```
Governed slices: S1, S2, S3, S4, S5

#### D6

```text
Edge cases: branch deleted between list and click gets a clean 409 refusal; empty repository shows an honest empty state; diff against default with missing merge base diffs against the empty tree
```
Governed slices: S2, S5

### Constraints

None.

### Reuse

None.

### Impact

route table

src\/routes\/web\.rs

Changed

```text
Three new routes under /repositories/{repository}/branches
```

repository page props

src\/http\/handlers\/repositories\.rs \+ resources\/js\/pages\/Repositories\/Show\.tsx

Changed

```text
Branches tab needs the branch list passed from show; Show.tsx gains a branches section
```

diff parser

src\/support\/worktree\.rs

Changed

```text
Generalize the git-diff text parser to parse an arbitrary diff (branch range), not only the worktree diff
```

### Agreement

branches prop JSON shape \(name\, default\, sha\, subject\, author\, date\, ahead\, behind\, latest run\, CR links\) consumed by Repositories\/Show and Branches\/Show

src\/http\/handlers\/repositories\.rs\, src\/http\/handlers\/branches\.rs

Producer

Migrated

```text
Handlers produce the props the Inertia pages consume; shape fixed once, both sides
```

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
Branch list/detail/create/delete/permissions behave end to end over HTTP against a real git repo
```

tests\/branches\.rs

```text
cargo test --test branches
```

### Contract tests

#### T2

```text
HTTP contract of the branches routes: auth required, view/write policy enforced, 409 refusals carry messages
```

web routes \-\> handlers \-\> JSON\/Inertia props

src\/http\/handlers\/branches\.rs

resources\/js pages

```text
S1
```

tests\/branches\.rs

```text
cargo test --test branches
```

## Slices

### S1

#### Targets

src\/http\/handlers\/branches\.rs

Create

None.

src\/support\/git\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

src\/http\/handlers\/repositories\.rs

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/branches\.rs

Create

None.

tests\/branches\.rs

#### Verification

```text
cargo test --test branches
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET the repository page with tab=branches
```

```text
branches list
```

```text
missing branch
```

##### Promises

P1

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

Process\:\:new

src\/support\/git\.rs\:45

Extend

```text
Branch helpers extend the existing Process arg-array git helpers
```

route\.get

src\/routes\/web\.rs\:14

Reuse

```text
Branches routes register the same way
```

inertia\:\:render

src\/http\/handlers\/repositories\.rs\:261

Extend

```text
repositories::show gains the branches prop in the same render call
```

const TABS

resources\/js\/pages\/Repositories\/Show\.tsx\:90

Extend

```text
Add a branches tab to the existing tab list
```

pub async fn show

src\/http\/handlers\/branches\.rs\:88

CreateNew

```text
New handler file follows the resource-handler pattern
```

async fn

tests\/branches\.rs\:46

Extend

```text
branches tests follow the HTTP feature-test pattern (tests/change_requests.rs)
```

##### Impact

code target

src\/http\/handlers\/branches\.rs

Changed

```text
Slice S1 creates or extends this file
```

code target

src\/support\/git\.rs

Changed

```text
Slice S1 creates or extends this file
```

code target

src\/routes\/web\.rs

Changed

```text
Slice S1 creates or extends this file
```

code target

src\/http\/handlers\/repositories\.rs

Changed

```text
Slice S1 creates or extends this file
```

code target

resources\/js\/pages\/Repositories\/Show\.tsx

Changed

```text
Slice S1 creates or extends this file
```

code target

tests\/branches\.rs

Changed

```text
Slice S1 creates or extends this file
```

##### Agreement

branches data\/props contract between handlers and Inertia pages

src\/http\/handlers\/branches\.rs

Producer

Migrated

```text
Handler props shape fixed for the pages in this slice
```

##### Not applicable

prefactoring

```text
No existing code moves before this slice; S2 owns the single parse_diff extraction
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

###### T3

```text
Slice S1 behavior holds end to end over HTTP against a real git repository
```

tests\/branches\.rs

```text
cargo test --test branches
```

##### Contract tests

###### T4

```text
HTTP contract of the branches routes in slice S1: auth, policy, refusals
```

web routes \-\> handlers \-\> props

src\/http\/handlers\/branches\.rs

resources\/js pages

```text
S1
```

tests\/branches\.rs

```text
cargo test --test branches
```

### S2

#### Targets

resources\/js\/pages\/Branches\/Show\.tsx

Create

None.

src\/http\/handlers\/branches\.rs

Extend

None.

src\/support\/worktree\.rs

Extend

None.

tests\/branches\.rs

Extend

None.

tests\/branches\.rs

#### Verification

```text
cargo test --test branches
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /repositories/{id}/branches/{url-encoded name} for a branch ahead of the default
```

```text
commits not in default, files at head, diff vs default, runs, CRs, checkout instructions, open-CR prefill
```

```text
a 500 on a valid branch, or a wrong diff range
```

##### Promises

P2

#### Prefactoring

```text
Extract the git-diff text parser out of worktree::diff into a parse_diff(text) function; worktree::diff calls it
```

```text
worktree::diff output unchanged for existing change-request diffs (existing diff tests stay green)
```

tests\/diffs\.rs

##### Verification

```text
cargo test --test diffs
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

pub fn parse\_diff

src\/support\/worktree\.rs\:125

Extend

```text
Branch diff reuses the extracted parser
```

pub async fn show

src\/http\/handlers\/branches\.rs\:88

Extend

```text
Detail action extends the handler created by S1
```

export default function Show

resources\/js\/pages\/Branches\/Show\.tsx\:40

CreateNew

```text
New page follows the Inertia page pattern
```

async fn

tests\/branches\.rs\:46

Extend

```text
branches tests follow the HTTP feature-test pattern (tests/change_requests.rs)
```

##### Impact

code target

resources\/js\/pages\/Branches\/Show\.tsx

Changed

```text
Slice S2 creates or extends this file
```

code target

src\/http\/handlers\/branches\.rs

Changed

```text
Slice S2 creates or extends this file
```

code target

src\/support\/worktree\.rs

Changed

```text
Slice S2 creates or extends this file
```

code target

tests\/branches\.rs

Changed

```text
Slice S2 creates or extends this file
```

##### Agreement

branches data\/props contract between handlers and Inertia pages

src\/http\/handlers\/branches\.rs

Producer

Migrated

```text
Handler props shape fixed for the pages in this slice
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

###### T5

```text
Slice S2 behavior holds end to end over HTTP against a real git repository
```

tests\/branches\.rs

```text
cargo test --test branches
```

##### Contract tests

###### T6

```text
HTTP contract of the branches routes in slice S2: auth, policy, refusals
```

web routes \-\> handlers \-\> props

src\/http\/handlers\/branches\.rs

resources\/js pages

```text
S2
```

tests\/branches\.rs

```text
cargo test --test branches
```

### S3

#### Targets

src\/http\/handlers\/branches\.rs

Extend

None.

tests\/branches\.rs

Extend

None.

tests\/branches\.rs

#### Verification

```text
cargo test --test branches
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /repositories/{id}/branches as a write member
```

```text
ref created at the start point; invalid/duplicate refused 409; history event
```

```text
an invalid name accepted, or a duplicate created
```

##### Promises

P3

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

Valid

src\/http\/handlers\/branches\.rs\:26

Reuse

```text
Typed input validation follows the NewChangeRequest pattern
```

async fn

tests\/branches\.rs\:46

Extend

```text
branches tests follow the HTTP feature-test pattern (tests/change_requests.rs)
```

##### Impact

code target

src\/http\/handlers\/branches\.rs

Changed

```text
Slice S3 creates or extends this file
```

code target

tests\/branches\.rs

Changed

```text
Slice S3 creates or extends this file
```

##### Agreement

branches data\/props contract between handlers and Inertia pages

src\/http\/handlers\/branches\.rs

Producer

Migrated

```text
Handler props shape fixed for the pages in this slice
```

##### Not applicable

prefactoring

```text
No existing code moves before this slice; S2 owns the single parse_diff extraction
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

###### T7

```text
Slice S3 behavior holds end to end over HTTP against a real git repository
```

tests\/branches\.rs

```text
cargo test --test branches
```

##### Contract tests

###### T8

```text
HTTP contract of the branches routes in slice S3: auth, policy, refusals
```

web routes \-\> handlers \-\> props

src\/http\/handlers\/branches\.rs

resources\/js pages

```text
S3
```

tests\/branches\.rs

```text
cargo test --test branches
```

### S4

#### Targets

src\/http\/handlers\/branches\.rs

Extend

None.

tests\/branches\.rs

Extend

None.

tests\/branches\.rs

#### Verification

```text
cargo test --test branches
```

#### Supports

None.

None.

None.

#### Public oracle

```text
DELETE /repositories/{id}/branches/{branch} as a write member under each guard
```

```text
default and open-CR refused; unmerged needs the count; lease delete; worktree removed; history
```

```text
default branch deleted, open-CR branch deleted, or a concurrent push dropped
```

##### Promises

P3

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

pub fn refused

src\/support\/refusal\.rs\:13

Reuse

```text
Delete guards use the existing 409 Refusal
```

pub async fn destroy

src\/http\/handlers\/branches\.rs\:171

Extend

```text
Delete action extends the branches handler
```

async fn

tests\/branches\.rs\:46

Extend

```text
branches tests follow the HTTP feature-test pattern (tests/change_requests.rs)
```

##### Impact

code target

src\/http\/handlers\/branches\.rs

Changed

```text
Slice S4 creates or extends this file
```

code target

tests\/branches\.rs

Changed

```text
Slice S4 creates or extends this file
```

##### Agreement

branches data\/props contract between handlers and Inertia pages

src\/http\/handlers\/branches\.rs

Producer

Migrated

```text
Handler props shape fixed for the pages in this slice
```

##### Not applicable

prefactoring

```text
No existing code moves before this slice; S2 owns the single parse_diff extraction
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

###### T9

```text
Slice S4 behavior holds end to end over HTTP against a real git repository
```

tests\/branches\.rs

```text
cargo test --test branches
```

##### Contract tests

###### T10

```text
HTTP contract of the branches routes in slice S4: auth, policy, refusals
```

web routes \-\> handlers \-\> props

src\/http\/handlers\/branches\.rs

resources\/js pages

```text
S4
```

tests\/branches\.rs

```text
cargo test --test branches
```

### S5

#### Targets

tests\/branches\.rs

Extend

None.

resources\/js\/pages\/Branches\/Show\.tsx

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/branches\.rs

#### Verification

```text
cargo test --test branches && npm run types:check
```

#### Supports

None.

None.

None.

#### Public oracle

```text
read member, empty repo, slash-named branch, branch deleted between list and click
```

```text
read member sees data with can_write=false and gets 403 on mutations; empty list; slash names round-trip; missing branch is a 409
```

```text
a read member mutating, or a 500 on a missing branch
```

##### Promises

P4

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

pub struct RepositoryPolicy

src\/models\/repository\.rs\:30

Reuse

```text
view/write policy already encodes membership roles
```

const TABS

resources\/js\/pages\/Repositories\/Show\.tsx\:90

Reuse

```text
Read members see the tab; actions stay behind can_write
```

export default function Show

resources\/js\/pages\/Branches\/Show\.tsx\:40

Extend

```text
Detail page gates forms on can_write
```

async fn

tests\/branches\.rs\:46

Extend

```text
branches tests follow the HTTP feature-test pattern (tests/change_requests.rs)
```

##### Impact

code target

tests\/branches\.rs

Changed

```text
Slice S5 creates or extends this file
```

code target

resources\/js\/pages\/Branches\/Show\.tsx

Changed

```text
Slice S5 creates or extends this file
```

code target

resources\/js\/pages\/Repositories\/Show\.tsx

Changed

```text
Slice S5 creates or extends this file
```

##### Agreement

branches data\/props contract between handlers and Inertia pages

src\/http\/handlers\/branches\.rs

Producer

Migrated

```text
Handler props shape fixed for the pages in this slice
```

##### Not applicable

prefactoring

```text
No existing code moves before this slice; S2 owns the single parse_diff extraction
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

###### T11

```text
Slice S5 behavior holds end to end over HTTP against a real git repository
```

tests\/branches\.rs

```text
cargo test --test branches
```

##### Contract tests

###### T12

```text
HTTP contract of the branches routes in slice S5: auth, policy, refusals
```

web routes \-\> handlers \-\> props

src\/http\/handlers\/branches\.rs

resources\/js pages

```text
S5
```

tests\/branches\.rs

```text
cargo test --test branches
```

## ADRs

None.
