# Architecture brief: workflow\-authoring

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
One shared builder component serves both the New (create) and Edit pages. The raw TOML buffer is the single submitted payload — the source of truth on save; the structured form regenerates the buffer on every change, and raw edits update the buffer directly. Switching form→raw never loses form edits (the buffer is regenerated from the form); switching raw→form warns and requires confirmation when the raw buffer differs from the form-generated TOML, so no edit is silently discarded.
```

#### D2

```text
Edit prefills from the server-parsed model: GET /repositories/{r}/workflows/{*path}/edit validates the path (^\.kiln/workflows/[a-z0-9][a-z0-9-]*\.toml$), reads the file on the default branch, parses it strictly, and renders the builder with the raw text, the parsed model serialized to JSON (the form model), and a representability flag. A file whose shape the form cannot represent (unknown uses, extra with-keys, step/job display names, non-slug job keys, run steps with with/required) opens in raw mode with a notice instead of corrupting it.
```

#### D3

```text
The store endpoint accepts either name (create) or path (edit) plus toml; the path is validated server-side against the safe-filename pattern and refused otherwise; the name is derived from the path stem. create_workflow already distinguishes add vs update by file existence on the default branch, so edits reuse it unchanged apart from the CR body wording (Adds vs Updates the exact path). Parse always runs before any worktree write; a parse failure refuses with the file named and creates no CR. Write-role authorization and ensure_writable apply on every builder route.
```

#### D4

```text
WorkflowFile and its nested types gain Serialize (with skip_serializing_if on optional fields) so the edit handler can hand the form the exact parsed model; a form_representable() check on WorkflowFile decides form vs raw mode. The client keeps a pure TS module (workflow_toml.ts) that maps the model to form state and back to TOML; the server re-parses every submitted TOML strictly, so a generator bug can never persist silently.
```

### Constraints

#### K1

```text
Touch nothing outside the workflow builder scope: routes, workflow_builder handler, create_workflow action, definition.rs (Serialize + representability), Workflows pages, shared builder component, Repositories/Show workflows tab, and the workflow builder/round-trip tests. No renames, no visual TOML highlighting, no arbitrary includes (out of scope per #19).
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

None.

### Contract tests

None.

## Slices

### S1

#### Targets

resources\/js\/pages\/Workflows\/Edit\.tsx

Create

None.

src\/routes\/web\.rs

Extend

None.

src\/http\/handlers\/workflow\_builder\.rs

Extend

None.

src\/actions\/create\_workflow\.rs

Extend

None.

src\/workflows\/definition\.rs

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/workflow\_builder\.rs

Extend

None.

tests\/workflow\_builder\.rs

#### Verification

```text
cargo test workflow_builder -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /repositories/{id}/workflows/edit/{path} then POST /repositories/{id}/workflows with path and toml
```

```text
the edit page carries the parsed model and raw text; the POST validates the TOML and creates an 'Update workflow: <name>' change request whose worktree updates exactly that file and fires the config check
```

```text
the edit writes a new file, skips validation, or creates no change request
```

##### Promises

P6

P1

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
No code moves before behavior changes: the edit route, path-validated store, Serialize derives, and shared builder component are added alongside the existing create flow, which stays intact until the slices land; existing workflow_builder tests keep passing unchanged through the extend.
```

contract_tests

```text
The builder's contract is the strict TOML parse plus the HTTP route/CR assertions already declared as the slice oracle and public oracle; there is no separate producer/consumer port pair beyond the handler→create_workflow→worktree path covered by tests/workflow_builder.rs and tests/workflow_roundtrip.rs.
```

architectural_tests

```text
No cross-cutting architectural obligation beyond the declared verification: the feature extends existing routes/handlers within the established Laravel-for-Rust structure; the declared cargo test commands plus npm types:check/check/build cover the touched files.
```

agreement

```text
No external producer/consumer contract changes: the Inertia page props and the POST /workflows payload extend existing shapes (optional path field) consumed only by the builder pages; the strict TOML schema is unchanged.
```

reuse

```text
Existing code is reused as-is: create_workflow already handles add-vs-update and the evidence flow; the builder reuses the existing New page patterns and form components; new code is additive.
```

impact

```text
Impact is confined to the declared targets: definition.rs gains Serialize derives and a representability check (deserialization unchanged), the handler gains an edit action and an optional path input, pages gain the shared builder; no other caller of these APIs changes behavior.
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

resources\/js\/components\/workflow\_toml\.ts

Create

None.

resources\/js\/components\/workflow\_builder\.tsx

Create

None.

tests\/workflow\_roundtrip\.rs

Create

None.

resources\/js\/pages\/Workflows\/New\.tsx

Extend

None.

resources\/js\/pages\/Workflows\/Edit\.tsx

Extend

None.

src\/workflows\/definition\.rs

Extend

None.

tests\/workflow\_roundtrip\.rs

#### Verification

```text
cargo test workflow -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Sample workflows with inputs, branches, cron, concurrency, review, job keys and run/agent/person steps are parsed, serialized to the form model, regenerated to TOML, and saved through the edit path
```

```text
the regenerated TOML parses to a workflow equal to the original model, and the edit page prefills every field
```

```text
any key (input, branch filter, cron, review, output, artifact, timeout, needs, agent model/required, person role) is dropped or changed
```

##### Promises

P7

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

None.

##### Impact

None.

##### Agreement

None.

##### Not applicable

prefactoring

```text
No code moves before behavior changes: the edit route, path-validated store, Serialize derives, and shared builder component are added alongside the existing create flow, which stays intact until the slices land; existing workflow_builder tests keep passing unchanged through the extend.
```

contract_tests

```text
The builder's contract is the strict TOML parse plus the HTTP route/CR assertions already declared as the slice oracle and public oracle; there is no separate producer/consumer port pair beyond the handler→create_workflow→worktree path covered by tests/workflow_builder.rs and tests/workflow_roundtrip.rs.
```

architectural_tests

```text
No cross-cutting architectural obligation beyond the declared verification: the feature extends existing routes/handlers within the established Laravel-for-Rust structure; the declared cargo test commands plus npm types:check/check/build cover the touched files.
```

agreement

```text
No external producer/consumer contract changes: the Inertia page props and the POST /workflows payload extend existing shapes (optional path field) consumed only by the builder pages; the strict TOML schema is unchanged.
```

reuse

```text
Existing code is reused as-is: create_workflow already handles add-vs-update and the evidence flow; the builder reuses the existing New page patterns and form components; new code is additive.
```

impact

```text
Impact is confined to the declared targets: definition.rs gains Serialize derives and a representability check (deserialization unchanged), the handler gains an edit action and an optional path input, pages gain the shared builder; no other caller of these APIs changes behavior.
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

resources\/js\/components\/workflow\_builder\.tsx

Extend

None.

resources\/js\/pages\/Workflows\/Edit\.tsx

Extend

None.

src\/http\/handlers\/workflow\_builder\.rs

Extend

None.

tests\/workflow\_builder\.rs

Extend

None.

tests\/workflow\_builder\.rs

#### Verification

```text
cargo test workflow_builder -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /repositories/{id}/workflows with invalid raw toml; GET the edit page of an unrepresentable or unparseable file; toggle form/raw in the builder
```

```text
invalid TOML is refused with the file named and no change request is created; unrepresentable/unparseable files open in raw mode with a notice; switching raw→form warns when the buffer differs from the form
```

```text
a change request is created from invalid TOML, or an unrepresentable file is silently rewritten by the form
```

##### Promises

P8

P1

P4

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
No code moves before behavior changes: the edit route, path-validated store, Serialize derives, and shared builder component are added alongside the existing create flow, which stays intact until the slices land; existing workflow_builder tests keep passing unchanged through the extend.
```

contract_tests

```text
The builder's contract is the strict TOML parse plus the HTTP route/CR assertions already declared as the slice oracle and public oracle; there is no separate producer/consumer port pair beyond the handler→create_workflow→worktree path covered by tests/workflow_builder.rs and tests/workflow_roundtrip.rs.
```

architectural_tests

```text
No cross-cutting architectural obligation beyond the declared verification: the feature extends existing routes/handlers within the established Laravel-for-Rust structure; the declared cargo test commands plus npm types:check/check/build cover the touched files.
```

agreement

```text
No external producer/consumer contract changes: the Inertia page props and the POST /workflows payload extend existing shapes (optional path field) consumed only by the builder pages; the strict TOML schema is unchanged.
```

reuse

```text
Existing code is reused as-is: create_workflow already handles add-vs-update and the evidence flow; the builder reuses the existing New page patterns and form components; new code is additive.
```

impact

```text
Impact is confined to the declared targets: definition.rs gains Serialize derives and a representability check (deserialization unchanged), the handler gains an edit action and an optional path input, pages gain the shared builder; no other caller of these APIs changes behavior.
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
