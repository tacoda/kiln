# Architecture brief: trace

## Paradigm

procedural

## Shared records

### Decisions

#### D1

```text
Trace is a prop on the existing pages, not new routes: the commit page gains a trace panel resolving the landed change request by exact ChangeRequest.merge_commit_sha match (the fast-forward landing commit; an ancestor check is unsound after the land because the base branch has moved onto the tip, so non-landing commits honestly show as unlinked), with approvals, agent runs, and the deciding firing riding along; the code page computes blame only for ?trace=1 on a blob
```

#### D2

```text
Blame runs one read-only git blame --porcelain against refs/heads/{branch} with the path after --, a 30s timeout, validate_tree_path, a size cap, a binary guard, and a line cap; the commits-that-touched-this-file list (git log capped at 50) rides along as the fallback for unsupported files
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

### S2

#### Targets

tests\/trace\.rs

Create

None.

src\/http\/handlers\/commits\.rs

Extend

None.

resources\/js\/pages\/Commits\/Show\.tsx

Extend

None.

resources\/js\/pages\/Commits\/Index\.tsx

Extend

None.

tests\/trace\.rs

#### Verification

```text
cargo test --test trace -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Open /repositories/{id}/commit/{sha} of a landed change request
```

```text
The page shows the linked CR #n with its title and state, the approvals on it, a discussion link, and its agent sessions with links; an imported or direct commit shows commit metadata plus the honest not-from-a-CR note
```

```text
A landed commit shows no CR link, or an unlinked commit claims to come from a CR
```

##### Promises

P5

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
No prefactoring move was declared or needed; the slices extend existing handlers/support in place, each committed green
```

reuse

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

impact

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

agreement

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

architectural_tests

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

contract_tests

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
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

src\/support\/git\.rs

Extend

None.

src\/http\/handlers\/code\.rs

Extend

None.

resources\/js\/pages\/Code\/Show\.tsx

Extend

None.

tests\/trace\.rs

Extend

None.

tests\/trace\.rs

#### Verification

```text
cargo test --test trace blame -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Open a file in the code browser and toggle "Trace lines" (?trace=1)
```

```text
Each line shows the author, date, short sha and message of the commit that last touched it, linking to /commit/{sha}; binary/too-large files show the fallback commit list
```

```text
Lines map to the wrong commits, the toggle is missing for text files, or binary files render blame
```

##### Promises

P6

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
No prefactoring move was declared or needed; the slices extend existing handlers/support in place, each committed green
```

reuse

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

impact

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

agreement

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

architectural_tests

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

contract_tests

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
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

tests\/trace\.rs

Extend

None.

src\/support\/git\.rs

Extend

None.

tests\/trace\.rs

#### Verification

```text
cargo test --test trace -- --test-threads=1 && cargo clippy --all-targets -- -D warnings
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Hit the trace routes as a stranger, with traversal paths, missing refs, and binary/oversized files on a real repo with a landed CR
```

```text
Strangers get 403, traversal paths and missing refs are clean refusals, blame never runs on binary/oversized paths, and the real-git tests pass
```

```text
A stranger reads a trace, a traversal path reaches git, or a guard is missing
```

##### Promises

P7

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
No prefactoring move was declared or needed; the slices extend existing handlers/support in place, each committed green
```

reuse

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

impact

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

agreement

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

architectural_tests

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
```

contract_tests

```text
Not applicable: the slice extends the existing code-browser/commit handlers and git support in place; no shared contract, symbol or test architecture changed beyond the declared targets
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
