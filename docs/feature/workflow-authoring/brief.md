# Product brief: workflow\-authoring

## Request

```text
## Outcome

Any `.kiln/workflows/*.toml` can be created or edited entirely in the browser — including advanced shapes — with validation and a change request, so no one needs to hand-edit TOML in a worktree.

## Why now

The builder can only create a new file and its form omits supported shapes (inputs, branches/other advanced keys); review F-27 and PM/T-2 remain open. The workflow language is the product's core; authoring must be first-class.

## Requirements

- **Edit existing**: from the repository Workflows tab and the workflow page, an Edit action opens the builder for an existing workflow path on the default branch, prefilled from the parsed file. Saving creates a change request that updates that exact file (not a new file), validates TOML before creating, and lands through the normal evidence flow/config check like the current create flow. Title/body of the CR describe the workflow change.
- **Structured form completeness**: the form covers all supported workflow keys: name, triggers (push/change_request/manual/schedule, branches), cron, concurrency, manual inputs (name/type/required/default/choices/description), jobs (needs, environment, environment_vars, outputs, artifacts, timeout_minutes), steps (run, `kiln/agent` with prompt/model/required, `kiln/person` with message/role), and the new review table when it exists (`#15`). Keep exact generated TOML upstream-friendly once formatting is stable. Round-tripping a parsed file through the form must preserve semantics.
- **Raw TOML mode**: a toggle/tab showing the full TOML for direct editing. Saving validates with the strict parser and shows errors with the file/field named; invalid TOML never creates a CR. Switching between form and raw must not silently discard edits (define behavior clearly: raw becomes source of truth on save; warn if switching would overwrite).
- **UX**: clear field labels, hints, add/remove job/step/input rows, validation errors inline; when an existing file contains a shape the form can't represent, default/require raw mode rather than corrupting it. Keep server-side path validation (only `.kiln/workflows/*.toml`, safe filename) and write-role authorization. Use existing `create_workflow` path extended for edits; parse before persisting.
- Tests: create still works; edit existing updates file on the CR; round-trip sample workflows with inputs/branches/person/agent/outputs/artifacts; invalid raw TOML returns inline error with no CR; path permissions; existing workflow builder tests updated.

## Acceptance criteria

- [ ] Create and edit workflows in browser; edit writes the existing file through a change request.
- [ ] All supported schema keys are representable in structured or raw mode; round-trip does not lose semantics.
- [ ] Invalid input refused with clear messages and no side effects.
- [ ] Tests, types, lint, build pass.

## Out of scope

Renaming/moving workflow files, visual TOML syntax highlighting (nice if easy), arbitrary includes.

## Dependencies

Independent; coordinate with `#20` (workflow page links to edit) and `#15` if review schema lands first.
```

## Work

L

```text
Any .kiln/workflows/*.toml can be created or edited entirely in the browser — structured form and raw TOML mode — with strict validation and a change request, so no one needs to hand-edit TOML in a worktree
```

### Rework

None.

## Promises

### P1

Outcome

```text
Any `.kiln/workflows/*.toml` can be created or edited entirely in the browser — structured form or raw TOML mode — with strict validation and a change request, so no one needs to hand-edit TOML in a worktree.
```

#### Amendment

None.

### P2

Scenario

```text
Edit on an existing workflow updates that exact file through a change request
```

```text
a repository's Workflows tab lists the default branch's `.kiln/workflows/*.toml` files for a write member
```

```text
the member chooses Edit on a workflow
```

```text
the builder opens for that exact path on the default branch prefilled from the parsed file; saving validates the TOML first and creates a change request that updates that exact file (not a new file), landing through the normal evidence flow and config check, with the CR title and body describing the workflow change
```

#### Amendment

None.

### P3

Scenario

```text
All supported workflow keys are representable in the structured form
```

```text
a parsed workflow file whose shape the form covers — name, triggers (push/change_request/manual/schedule, branches), cron, concurrency, manual inputs (name/type/required/default/choices/description), jobs (needs, environment, environment_vars, outputs, artifacts, timeout_minutes), steps (run, kiln/agent with prompt/model/required, kiln/person with message/role), and the [review] table
```

```text
the member edits the workflow in the structured form and saves
```

```text
every supported key is editable in the form and round-tripping the parsed file through the form preserves semantics (the saved TOML parses to the same workflow)
```

#### Amendment

None.

### P4

Scenario

```text
Raw TOML mode edits the full file directly and never loses edits on mode switch
```

```text
the builder is open in form or raw mode
```

```text
the member toggles modes or saves in raw mode
```

```text
raw mode shows the full TOML for direct editing; saving validates with the strict parser and shows errors naming the file and field; invalid TOML never creates a change request; switching modes never silently discards edits — raw is the source of truth on save and switching warns when it would overwrite
```

#### Amendment

None.

### P5

Scenario

```text
The builder keeps server-side path validation, write-role authorization, and safe defaults for unrepresentable files
```

```text
a request to the workflow builder endpoints (new, edit, store) from a member of any role
```

```text
the member opens the builder or saves a workflow
```

```text
only `.kiln/workflows/*.toml` with a safe filename is accepted server-side and only write-role members can use the builder; validation errors show inline; when an existing file contains a shape the form cannot represent, the builder defaults to raw mode rather than corrupting it
```

#### Amendment

None.

### P6

Outcome

```text
Edit existing workflows end-to-end through a validated change request
```

#### Amendment

None.

### P7

Outcome

```text
The structured form covers all supported keys and round-trips semantically
```

#### Amendment

None.

### P8

Outcome

```text
Raw TOML mode with strict validation, inline errors, safe mode switching, and raw default for unrepresentable files
```

#### Amendment

None.

## Scope

None.

## Decisions

None.

## Journey

None.

## Slices

### S1

```text
Edit on the Workflows tab opens the builder prefilled for the existing path on the default branch, and saving updates that exact file through a validated change request
```

#### Promises

P6

P1

P2

#### Depends on

None.

#### Slice work

None.

### S2

```text
The structured form covers every supported workflow key and round-trips a parsed file without losing semantics
```

#### Promises

P7

P1

P3

#### Depends on

None.

#### Slice work

None.

### S3

```text
Raw TOML mode validates strictly on save, shows inline errors, never discards edits silently on mode switch, and is the default for files the form cannot represent
```

#### Promises

P8

P1

P4

P5

#### Depends on

None.

#### Slice work

None.
