# Architecture brief: agent\-terminal\-outcomes

## Paradigm

procedural

## Shared records

### Decisions

#### D1

```text
Duty work isolation: a duty agent (file=true) never opens a CR up front; it runs on temp branch kiln/agent-{run_id} with worktree under storage/agent-worktrees/{id}, both cut from the default branch, and files only on real changes.
```

#### D2

```text
Cooperative cancellation: cancellation is a DB flag the agent loop polls between LLM turns, before each tool call, and every 250ms while a command runs; run_command child processes are stopped on cancel; AgentStatus::Cancelled is terminal and never overwritten.
```

### Constraints

None.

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

None.

### Contract tests

None.

## Slices

### S1

#### Targets

src\/workflows\/agent\_session\.rs

Extend

None.

src\/support\/git\.rs

Extend

None.

src\/support\/mod\.rs

Extend

None.

src\/workflows\/build\_pipeline\.rs

Extend

None.

src\/workflows\/mod\.rs

Extend

None.

resources\/js\/pages\/AgentRuns\/Show\.tsx

Extend

None.

resources\/js\/pages\/Builds\/Show\.tsx

Extend

None.

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

None.

tests\/agents\.rs

Extend

None.

tests\/agents\.rs

#### Verification

```text
cargo test --test agents -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
kiln/agent step with file=true
```

```text
CR filed from temp branch on changes; no CR and cleanup otherwise, reason in step output
```

```text
empty CR or leaked temp branch/worktree
```

##### Promises

P1

P4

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
No prefactoring move was declared or needed; the change extends existing modules in place and the whole suite stayed green throughout, so no before/after preservation evidence applies.
```

reuse

```text
No existing shared module was reused or generalized; helpers (duty_branch/duty_worktree_dir) are new and used only by the duty path.
```

impact

```text
No other feature or module consumes the changed behavior; existing callers of agent_session/build_pipeline keep their signatures.
```

agreement

```text
No product/design agreement row applies to this slice beyond the recorded promises.
```

architectural_tests

```text
Behavior is covered through the driving HTTP/workflow ports in tests/agents.rs; no separate architectural test layer exists in this repo.
```

contract_tests

```text
The HTTP contract is exercised end-to-end via route tests in tests/agents.rs (cancel endpoints, page props); no separate contract-test harness exists.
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

src\/models\/agent\_run\.rs

Extend

None.

src\/workflows\/agent\_session\.rs

Extend

None.

src\/workflows\/build\_pipeline\.rs

Extend

None.

tests\/agents\.rs

Extend

None.

tests\/agents\.rs

#### Verification

```text
cargo test --test agents -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
failing, timing-out or cancelled agent step
```

```text
step and run record Failed/Cancelled with reason
```

```text
stuck Running/Pending without reason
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

None.

##### Impact

None.

##### Agreement

None.

##### Not applicable

prefactoring

```text
No prefactoring move was declared or needed; the change extends existing modules in place and the whole suite stayed green throughout, so no before/after preservation evidence applies.
```

reuse

```text
No existing shared module was reused or generalized; helpers (duty_branch/duty_worktree_dir) are new and used only by the duty path.
```

impact

```text
No other feature or module consumes the changed behavior; existing callers of agent_session/build_pipeline keep their signatures.
```

agreement

```text
No product/design agreement row applies to this slice beyond the recorded promises.
```

architectural_tests

```text
Behavior is covered through the driving HTTP/workflow ports in tests/agents.rs; no separate architectural test layer exists in this repo.
```

contract_tests

```text
The HTTP contract is exercised end-to-end via route tests in tests/agents.rs (cancel endpoints, page props); no separate contract-test harness exists.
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

src\/http\/handlers\/build\_cancels\.rs

Extend

None.

src\/workflows\/agent\_session\.rs

Extend

None.

src\/workflows\/build\_pipeline\.rs

Extend

None.

tests\/agents\.rs

Extend

None.

tests\/agents\.rs

#### Verification

```text
cargo test --test agents -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /builds/{id}/cancels during an agent session
```

```text
session Cancelled, child processes stopped, lock/queue freed
```

```text
session keeps running or lock held
```

##### Promises

P5

P3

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
No prefactoring move was declared or needed; the change extends existing modules in place and the whole suite stayed green throughout, so no before/after preservation evidence applies.
```

reuse

```text
No existing shared module was reused or generalized; helpers (duty_branch/duty_worktree_dir) are new and used only by the duty path.
```

impact

```text
No other feature or module consumes the changed behavior; existing callers of agent_session/build_pipeline keep their signatures.
```

agreement

```text
No product/design agreement row applies to this slice beyond the recorded promises.
```

architectural_tests

```text
Behavior is covered through the driving HTTP/workflow ports in tests/agents.rs; no separate architectural test layer exists in this repo.
```

contract_tests

```text
The HTTP contract is exercised end-to-end via route tests in tests/agents.rs (cancel endpoints, page props); no separate contract-test harness exists.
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

src\/http\/handlers\/agent\_run\_cancels\.rs

Create

None.

src\/http\/handlers\/mod\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

src\/http\/handlers\/agent\_runs\.rs

Extend

None.

src\/http\/handlers\/builds\.rs

Extend

None.

resources\/js\/pages\/AgentRuns\/Index\.tsx

Extend

None.

resources\/js\/pages\/AgentRuns\/Show\.tsx

Extend

None.

tests\/agents\.rs

Extend

None.

tests\/agents\.rs

#### Verification

```text
cargo test --test agents -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /agent-runs/{id}/cancels and the session/build/CR pages
```

```text
writers cancel running sessions (409 when terminal); pages link both ways; StatusBadge styles cancelled
```

```text
non-writer cancel, terminal cancel, missing link or styling
```

##### Promises

P6

P3

P4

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
No prefactoring move was declared or needed; the change extends existing modules in place and the whole suite stayed green throughout, so no before/after preservation evidence applies.
```

reuse

```text
No existing shared module was reused or generalized; helpers (duty_branch/duty_worktree_dir) are new and used only by the duty path.
```

impact

```text
No other feature or module consumes the changed behavior; existing callers of agent_session/build_pipeline keep their signatures.
```

agreement

```text
No product/design agreement row applies to this slice beyond the recorded promises.
```

architectural_tests

```text
Behavior is covered through the driving HTTP/workflow ports in tests/agents.rs; no separate architectural test layer exists in this repo.
```

contract_tests

```text
The HTTP contract is exercised end-to-end via route tests in tests/agents.rs (cancel endpoints, page props); no separate contract-test harness exists.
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
