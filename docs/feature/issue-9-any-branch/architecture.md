# Architecture brief: issue\-9\-any\-branch

## Paradigm

procedural

## Shared records

None.

## Slices

### S1

#### Targets

src\/actions\/open\_change\_request\.rs

Extend

```text
open a CR on a chosen base/head
```

src\/actions\/mod\.rs

Extend

```text
open a CR on a chosen base/head
```

src\/http\/handlers\/change\_requests\.rs

Extend

```text
open a CR on a chosen base/head
```

src\/http\/handlers\/branches\.rs

Extend

```text
open a CR on a chosen base/head
```

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

```text
open a CR on a chosen base/head
```

resources\/js\/pages\/Branches\/Show\.tsx

Extend

```text
open a CR on a chosen base/head
```

tests\/change\_requests\.rs

Extend

```text
open a CR on a chosen base/head
```

tests\/common\/mod\.rs

Extend

```text
open a CR on a chosen base/head
```

tests\/change\_requests\.rs

#### Verification

```text
env DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/laravel DB_CONNECTION=postgres cargo test --test change_requests -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

None.

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

None.

##### Impact

None.

##### Agreement

None.

##### Not applicable

prefactoring

```text
No prefactoring was needed: the change extends existing modules in place (renames plus new optional parameters) and every behavior was already pinned by the existing suite, which stayed green throughout.
```

architectural_tests

```text
No separate architectural-test artifact: module boundaries are pinned by the port-level integration suite (tests/*.rs) that drives the app over HTTP and git only.
```

contract_tests

```text
HTTP and git surfaces are the only contracts; they are pinned end-to-end by the port-level suite (tests/*.rs).
```

reuse

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

impact

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

agreement

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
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

None.

### S2

#### Targets

src\/actions\/land\_change\_request\.rs

Extend

```text
land/close keep the head branch
```

src\/http\/handlers\/change\_request\_closes\.rs

Extend

```text
land/close keep the head branch
```

src\/http\/handlers\/change\_request\_rebases\.rs

Extend

```text
land/close keep the head branch
```

src\/support\/worktree\.rs

Extend

```text
land/close keep the head branch
```

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

```text
land/close keep the head branch
```

tests\/rebases\.rs

Extend

```text
land/close keep the head branch
```

tests\/rebases\.rs

#### Verification

```text
env DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/laravel DB_CONNECTION=postgres cargo test --test change_requests --test rebases -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

None.

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

None.

##### Impact

None.

##### Agreement

None.

##### Not applicable

prefactoring

```text
No prefactoring was needed: the change extends existing modules in place (renames plus new optional parameters) and every behavior was already pinned by the existing suite, which stayed green throughout.
```

architectural_tests

```text
No separate architectural-test artifact: module boundaries are pinned by the port-level integration suite (tests/*.rs) that drives the app over HTTP and git only.
```

contract_tests

```text
HTTP and git surfaces are the only contracts; they are pinned end-to-end by the port-level suite (tests/*.rs).
```

reuse

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

impact

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

agreement

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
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

None.

### S3

#### Targets

src\/jobs\/after\_push\.rs

Extend

```text
runs fire on any branch
```

src\/workflows\/definition\.rs

Extend

```text
runs fire on any branch
```

src\/http\/handlers\/git\.rs

Extend

```text
runs fire on any branch
```

src\/http\/handlers\/workflow\_runs\.rs

Extend

```text
runs fire on any branch
```

src\/support\/git\.rs

Extend

```text
runs fire on any branch
```

src\/support\/mod\.rs

Extend

```text
runs fire on any branch
```

src\/http\/handlers\/repositories\.rs

Extend

```text
runs fire on any branch
```

src\/actions\/create\_workflow\.rs

Extend

```text
runs fire on any branch
```

src\/jobs\/due\_workflows\.rs

Extend

```text
runs fire on any branch
```

src\/models\/mirror\.rs

Extend

```text
runs fire on any branch
```

src\/workflows\/build\_pipeline\.rs

Extend

```text
runs fire on any branch
```

src\/workflows\/declared\_review\.rs

Extend

```text
runs fire on any branch
```

resources\/js\/pages\/Dashboard\.tsx

Extend

```text
runs fire on any branch
```

tests\/workflows\.rs

Extend

```text
runs fire on any branch
```

tests\/git\.rs

Extend

```text
runs fire on any branch
```

tests\/evidence\.rs

Extend

```text
runs fire on any branch
```

tests\/mirrors\.rs

Extend

```text
runs fire on any branch
```

tests\/e2e\/core\-loop\.mjs

Extend

```text
runs fire on any branch
```

tests\/workflows\.rs

#### Verification

```text
env DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/laravel DB_CONNECTION=postgres cargo test --test workflows --test git --test evidence -- --test-threads=1
```

#### Supports

tests\/git\.rs

tests\/evidence\.rs

None.

None.

#### Public oracle

None.

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

None.

##### Impact

None.

##### Agreement

None.

##### Not applicable

prefactoring

```text
No prefactoring was needed: the change extends existing modules in place (renames plus new optional parameters) and every behavior was already pinned by the existing suite, which stayed green throughout.
```

architectural_tests

```text
No separate architectural-test artifact: module boundaries are pinned by the port-level integration suite (tests/*.rs) that drives the app over HTTP and git only.
```

contract_tests

```text
HTTP and git surfaces are the only contracts; they are pinned end-to-end by the port-level suite (tests/*.rs).
```

reuse

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

impact

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

agreement

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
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

None.

### S4

#### Targets

README\.md

Extend

```text
trunk-only copy removed from docs/UI
```

content\/\_index\.html

Extend

```text
trunk-only copy removed from docs/UI
```

docs\/index\.html

Extend

```text
trunk-only copy removed from docs/UI
```

docs\/plan\.md

Extend

```text
trunk-only copy removed from docs/UI
```

resources\/js\/pages\/ChangeRequests\/Diff\.tsx

Extend

```text
trunk-only copy removed from docs/UI
```

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Extend

```text
trunk-only copy removed from docs/UI
```

src\/console\/init\.rs

Extend

```text
trunk-only copy removed from docs/UI
```

src\/support\/code\_plan\.rs

Extend

```text
trunk-only copy removed from docs/UI
```

src\/http\/handlers\/build\_agent\_fixes\.rs

Extend

```text
trunk-only copy removed from docs/UI
```

tests\/agent\_fixes\.rs

Extend

```text
trunk-only copy removed from docs/UI
```

tests\/code\_plan\.rs

Extend

```text
trunk-only copy removed from docs/UI
```

tests\/repositories\.rs

Extend

```text
trunk-only copy removed from docs/UI
```

docs\/plan\.md

#### Verification

```text
grep -ri trunk README.md content docs/plan.md docs/index.html resources/js src tests && exit 1 || true
```

#### Supports

None.

None.

None.

#### Public oracle

None.

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

None.

##### Impact

None.

##### Agreement

None.

##### Not applicable

prefactoring

```text
No prefactoring was needed: the change extends existing modules in place (renames plus new optional parameters) and every behavior was already pinned by the existing suite, which stayed green throughout.
```

architectural_tests

```text
No separate architectural-test artifact: module boundaries are pinned by the port-level integration suite (tests/*.rs) that drives the app over HTTP and git only.
```

contract_tests

```text
HTTP and git surfaces are the only contracts; they are pinned end-to-end by the port-level suite (tests/*.rs).
```

reuse

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

impact

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

agreement

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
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

None.

### S5

#### Targets

tests\/change\_requests\.rs

Extend

```text
tests cover any-branch behavior
```

tests\/workflows\.rs

Extend

```text
tests cover any-branch behavior
```

tests\/rebases\.rs

Extend

```text
tests cover any-branch behavior
```

tests\/git\.rs

Extend

```text
tests cover any-branch behavior
```

tests\/common\/mod\.rs

Extend

```text
tests cover any-branch behavior
```

tests\/git\.rs

#### Verification

```text
env DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/laravel DB_CONNECTION=postgres cargo test -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

None.

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

None.

##### Impact

None.

##### Agreement

None.

##### Not applicable

prefactoring

```text
No prefactoring was needed: the change extends existing modules in place (renames plus new optional parameters) and every behavior was already pinned by the existing suite, which stayed green throughout.
```

architectural_tests

```text
No separate architectural-test artifact: module boundaries are pinned by the port-level integration suite (tests/*.rs) that drives the app over HTTP and git only.
```

contract_tests

```text
HTTP and git surfaces are the only contracts; they are pinned end-to-end by the port-level suite (tests/*.rs).
```

reuse

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

impact

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
```

agreement

```text
Single monolith, no pre-existing shared records to reuse or impact; no producer/consumer agreement beyond the HTTP+git ports pinned by the port-level suite.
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

None.

## ADRs

None.
