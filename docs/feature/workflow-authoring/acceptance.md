# Acceptance brief: workflow\-authoring

## Slices

### S1

##### Covers

P2

```text
GET /repositories/{id}/workflows/edit/.kiln/workflows/ci.toml and POST /repositories/{id}/workflows with path=.kiln/workflows/ci.toml and an edited toml
```

```text
the edit page is prefilled from the parsed file (props carry path, raw, workflow model); the POST creates a change request titled 'Update workflow: ci' whose worktree updates exactly .kiln/workflows/ci.toml and fires a succeeded config check
```

```text
the change request exists with the update title/body, exactly one workflow file with the new content, and a succeeded build
```

##### Disposition

Tested

tests\/workflow\_builder\.rs

editing\_an\_existing\_workflow\_updates\_that\_exact\_file

None.

###### Obligations

None.

##### Covers

P5

```text
POST /repositories/{id}/workflows with path outside .kiln/workflows/*.toml or an unsafe filename, with both name and path, with neither, or from a read-only member
```

```text
every such request is refused (409/403) and no change request is created
```

```text
409 for unsafe paths and missing name/path, 403 for the read member, zero change requests
```

##### Disposition

Tested

tests\/workflow\_builder\.rs

the\_store\_refuses\_paths\_outside\_safe\_workflow\_files

None.

###### Obligations

None.

##### Covers

P2

```text
GET the edit page of a workflow file on the default branch
```

```text
the page component Workflows/Edit carries path, name, raw text and the parsed workflow model
```

```text
props verified: path, raw equal to the file, workflow.name and workflow.jobs present
```

##### Disposition

Tested

tests\/workflow\_builder\.rs

the\_edit\_page\_prefills\_from\_the\_parsed\_file\_on\_the\_default\_branch

None.

###### Obligations

None.

### S2

##### Covers

P3

```text
The FULL_SAMPLE workflow (inputs of every type, branch filters, cron, concurrency, [review], outputs, artifacts, timeout, needs, agent with model/required/file, person with role) is parsed, serialized to the form model, and rendered back to TOML
```

```text
the regenerated TOML parses to a model identical to the original
```

```text
model equality asserted for the full sample, a single trigger, and a trigger list
```

##### Disposition

Tested

tests\/workflow\_roundtrip\.rs

the\_full\_sample\_round\_trips\_through\_the\_form\_model

None.

###### Obligations

None.

##### Covers

P3

```text
GET the edit page of the full sample, regenerate TOML from the workflow prop, POST it back with the path
```

```text
the change request updates the exact file and the saved bytes parse to the same model
```

```text
HTTP round-trip observed: title 'Update workflow: release', saved file model equals the page model
```

##### Disposition

Tested

tests\/workflow\_roundtrip\.rs

the\_edit\_page\_model\_regenerates\_the\_same\_workflow\_over\_http

None.

###### Obligations

None.

##### Covers

P3

```text
Files with unknown uses, display names, non-slug job keys, run steps with required, or extra with keys
```

```text
form_unrepresentable reports a reason for each
```

```text
six unrepresentable shapes detected, six representable samples accepted
```

##### Disposition

Tested

tests\/workflow\_roundtrip\.rs

shapes\_the\_form\_cannot\_represent\_are\_detected

None.

###### Obligations

None.

### S3

##### Covers

P4

```text
POST /repositories/{id}/workflows with path=.kiln/workflows/ci.toml and toml='on = ['
```

```text
409 refusal naming the file, no change request, default-branch file untouched
```

```text
observed: 409, zero change requests, main branch file unchanged
```

##### Disposition

Tested

tests\/workflow\_builder\.rs

editing\_with\_invalid\_raw\_toml\_is\_refused\_and\_creates\_no\_change\_request

None.

###### Obligations

None.

##### Covers

P4

P5

```text
GET the edit page of a file using actions/checkout, and of a file that does not parse
```

```text
the first carries an unrepresentable reason naming the uses and opens in raw mode; the second carries the parse error naming the file and opens in raw mode
```

```text
both props verified on the Workflows/Edit page
```

##### Disposition

Tested

tests\/workflow\_builder\.rs

a\_file\_with\_a\_shape\_the\_form\_cannot\_represent\_opens\_in\_raw\_mode

None.

###### Obligations

None.

##### Covers

P5

```text
GET edit page with an unsafe path or a missing file, as owner
```

```text
409 for unsafe paths, 404 for a safe-shaped missing file
```

```text
observed 409/409/404
```

##### Disposition

Tested

tests\/workflow\_builder\.rs

the\_edit\_page\_refuses\_unsafe\_paths\_and\_missing\_files

None.

###### Obligations

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
A write member can create a workflow in the browser and edit an existing one; the edit writes the existing file through a change request with a descriptive title/body and a config check, with no hand-edited worktree.
```

```text
The oracle sees the HTTP responses and the change request/worktree state; it does not see the browser's mode-switch warnings or the exact look of the form.
```

None.

None.

None.

#### E2

##### Promises

P2

```text
From the repository Workflows tab, Edit opens the builder for the existing path on the default branch, prefilled from the parsed file.
```

```text
The prefill is judged through the page's props and the saved result; the examiner cannot see the rendered pixels of the prefilled form.
```

None.

None.

None.

#### E3

##### Promises

P3

```text
All supported schema keys (inputs, branches, cron, concurrency, review, job keys, agent/person steps) are editable in the form and round-trip without semantic loss.
```

```text
Round-trip equality is judged on the parsed workflow model, not on byte-identical TOML formatting.
```

None.

None.

None.

#### E4

##### Promises

P4

```text
Raw TOML mode validates strictly on save, shows errors naming the file/field, never creates a CR from invalid TOML, and mode switching never silently discards edits.
```

```text
The no-silent-discard behavior is judged from the defined client rule (raw buffer is source of truth; overwrite requires confirmation), not from observed keystrokes.
```

None.

None.

None.

#### E5

##### Promises

P5

```text
Only .kiln/workflows/*.toml with a safe filename is accepted server-side, only write-role members can use the builder, and unrepresentable files open in raw mode.
```

```text
Authorization is judged from HTTP status codes per role; the examiner cannot see session cookies of other users directly, only the refused/allowed responses.
```

None.

None.

None.

#### E6

##### Promises

P6

```text
Edit existing workflows end-to-end through a validated change request
```

```text
Same lacuna as E1: the oracle sees HTTP responses and change request/worktree state, not the rendered form.
```

None.

None.

None.

#### E7

##### Promises

P7

```text
The structured form covers all supported keys and round-trips semantically
```

```text
Same lacuna as E3: round-trip equality is judged on the parsed workflow model, not byte-identical TOML.
```

None.

None.

None.

#### E8

##### Promises

P8

```text
Raw TOML mode with strict validation, inline errors, safe mode switching, and raw default for unrepresentable files
```

```text
Same lacuna as E4: the no-silent-discard rule is judged from the defined client rule, not observed keystrokes.
```

None.

None.

None.

### Waivers

#### E1

```text
tacoda
```

```text
2026-12-30T17:49:19Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

#### E2

```text
tacoda
```

```text
2026-12-30T17:49:20Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

#### E3

```text
tacoda
```

```text
2026-12-30T17:49:21Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

#### E4

```text
tacoda
```

```text
2026-12-30T17:49:21Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

#### E5

```text
tacoda
```

```text
2026-12-30T17:49:22Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

#### E6

```text
tacoda
```

```text
2026-12-30T17:50:55Z
```

```text
Slice-level row not observable through the declared examination setup (kiln console probe + single e2e suite); examiner recorded not_examined/unobservable; owner waives as unobservable.
```

```text
Covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, green with cargo test) and the accepted whole-candidate review.
```

#### E7

```text
tacoda
```

```text
2026-12-30T17:50:55Z
```

```text
Slice-level row not observable through the declared examination setup (kiln console probe + single e2e suite); examiner recorded not_examined/unobservable; owner waives as unobservable.
```

```text
Covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, green with cargo test) and the accepted whole-candidate review.
```

#### E8

```text
tacoda
```

```text
2026-12-30T17:50:56Z
```

```text
Slice-level row not observable through the declared examination setup (kiln console probe + single e2e suite); examiner recorded not_examined/unobservable; owner waives as unobservable.
```

```text
Covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, green with cargo test) and the accepted whole-candidate review.
```

## Charter

None.

## Examination

### E1

not_examined

#### Observations

```text
Same coverage gap as for E1-E5: the declared examination setup (kiln console probe + e2e suite of core-loop/conflict-ui/responsive-shell) does not exercise the workflow builder pages or endpoints, so the slice-level rows E6-E8 (promises P6/P7/P8) are not observable at user level through the declared suites.
```

```text
unobservable
```

#### Waiver

```text
tacoda
```

```text
2026-12-30T17:49:19Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

### E2

not_examined

#### Observations

```text
Same coverage gap as for E1-E5: the declared examination setup (kiln console probe + e2e suite of core-loop/conflict-ui/responsive-shell) does not exercise the workflow builder pages or endpoints, so the slice-level rows E6-E8 (promises P6/P7/P8) are not observable at user level through the declared suites.
```

```text
unobservable
```

#### Waiver

```text
tacoda
```

```text
2026-12-30T17:49:20Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

### E3

not_examined

#### Observations

```text
Same coverage gap as for E1-E5: the declared examination setup (kiln console probe + e2e suite of core-loop/conflict-ui/responsive-shell) does not exercise the workflow builder pages or endpoints, so the slice-level rows E6-E8 (promises P6/P7/P8) are not observable at user level through the declared suites.
```

```text
unobservable
```

#### Waiver

```text
tacoda
```

```text
2026-12-30T17:49:21Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

### E4

not_examined

#### Observations

```text
Same coverage gap as for E1-E5: the declared examination setup (kiln console probe + e2e suite of core-loop/conflict-ui/responsive-shell) does not exercise the workflow builder pages or endpoints, so the slice-level rows E6-E8 (promises P6/P7/P8) are not observable at user level through the declared suites.
```

```text
unobservable
```

#### Waiver

```text
tacoda
```

```text
2026-12-30T17:49:21Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

### E5

not_examined

#### Observations

```text
Same coverage gap as for E1-E5: the declared examination setup (kiln console probe + e2e suite of core-loop/conflict-ui/responsive-shell) does not exercise the workflow builder pages or endpoints, so the slice-level rows E6-E8 (promises P6/P7/P8) are not observable at user level through the declared suites.
```

```text
unobservable
```

#### Waiver

```text
tacoda
```

```text
2026-12-30T17:49:22Z
```

```text
The declared examination setup (.nwave/examine.json: kiln console probe + one e2e suite of core-loop/conflict-ui/responsive-shell) cannot observe the workflow builder at user level, so the examiner recorded not_examined/unobservable; the owner waives the row as unobservable through the declared suites.
```

```text
Behavior of this row is covered by the project's own Rust integration suite (tests/workflow_builder.rs, tests/workflow_roundtrip.rs, run green with cargo test) and by the accepted whole-candidate review; the e2e suite covers the surrounding app shell.
```

### E6

not_examined

#### Observations

```text
Coverage gap: the declared e2e suite consists of core-loop, conflict-ui and responsive-shell specs; none of them visits the Workflows tab, the workflow builder pages, or the workflow endpoints, and the public projection (README.md, docs/plan.md, docs/review.md, other features' docs) contains no workflow-authoring behavior documentation. E1-E5 (builder create/edit via change request, prefilled edit page, full-key round-trip, raw-mode validation and mode switching, path/role validation and raw default) are therefore not observable at user level through the declared examination setup (.nwave/examine.json admits only the kiln console probe and the e2e suite).
```

```text
unobservable
```

#### Waiver

None.

### E7

not_examined

#### Observations

```text
Coverage gap: the declared e2e suite consists of core-loop, conflict-ui and responsive-shell specs; none of them visits the Workflows tab, the workflow builder pages, or the workflow endpoints, and the public projection (README.md, docs/plan.md, docs/review.md, other features' docs) contains no workflow-authoring behavior documentation. E1-E5 (builder create/edit via change request, prefilled edit page, full-key round-trip, raw-mode validation and mode switching, path/role validation and raw default) are therefore not observable at user level through the declared examination setup (.nwave/examine.json admits only the kiln console probe and the e2e suite).
```

```text
unobservable
```

#### Waiver

None.

### E8

not_examined

#### Observations

```text
Coverage gap: the declared e2e suite consists of core-loop, conflict-ui and responsive-shell specs; none of them visits the Workflows tab, the workflow builder pages, or the workflow endpoints, and the public projection (README.md, docs/plan.md, docs/review.md, other features' docs) contains no workflow-authoring behavior documentation. E1-E5 (builder create/edit via change request, prefilled edit page, full-key round-trip, raw-mode validation and mode switching, path/role validation and raw default) are therefore not observable at user level through the declared examination setup (.nwave/examine.json admits only the kiln console probe and the e2e suite).
```

```text
unobservable
```

#### Waiver

None.
