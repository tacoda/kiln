# Product brief: secrets\-redaction

## Request

```text
## Outcome

Secret values stay secret: only admins manage environments/secrets, editing one variable never wipes the rest, values are masked in every stored/displayed log, transcript, search result and error, and changes are audited.

## Why now

Environment store/destroy require only `write`; the env editor shows a blank textarea so saving wipes existing variables; masking exists only in build-step streaming; agent transcripts, console output, search excerpts and stored failure messages can contain secrets; no audit of changes. Review F-17/F-18/S-2/S-3/S-9, team finding 5 remain open.

## Requirements

- **Authorization**: environment create/update/delete require `RepositoryPolicy::admin` (server-side); UI gates by `can_admin`; tests that a write member gets 403.
- **Per-key secret management**:
  - Redesign the environment/secrets UI: list variable names with secret/plain indicator and last-updated metadata; actions to add a key, set/rotate one value, delete one key, and optionally edit plain values; values are write-only (never sent back to the browser).
  - Server merges per key instead of replacing the whole encrypted JSON blob; submitting an empty value does not wipe anything; preserve compatibility with existing encrypted payload format/older rows. The "secret:" prefix/credential-name heuristics continue to mark secrets.
  - Validate names (env var format), prevent duplicate keys.
- **Redaction everywhere**: maintain a repository secret-value list for every execution context and redact before persisting where possible and before returning:
  - workflow run step output/stream and stored step output (exists, extend), console run output, agent session lines (prompt? don't redact user prompt? redact tool outputs, command output, error strings; at least all tool results and recorded messages), search excerpts/results, refusal/error messages stored on records, notification/journey summaries, artifact? (binary not practical; document).
  - Ensure provider keys, git tokens and mirror tokens never appear in logs/errors. Handle short/empty secret values safely (do not mask all text).
  - Add tests that echo a known secret through build step, agent tool output, console/command, and search and assert the raw value is absent from DB rows and HTTP responses.
- **Audit**: record history/audit events when an environment is created, a key is added/rotated/deleted, or an environment is retired (names/counts only, actor, time); visible via repository history. Show inline confirmations/errors using shared components.
- **Jobs/env delivery**: any job can still receive an environment via `environment_vars`; a deploy job with `environment` keeps the gate. Ensure values are passed only to children as before.
- Tests: admin-only 403s; per-key merge/rotate/delete does not disturb other keys; empty submit no-op; redaction coverage; audit events; existing secrets/masking tests updated.

## Acceptance criteria

- [ ] Only admins manage environments/secrets; UI reflects permissions.
- [ ] Editing/rotating/deleting one key never wipes others; values never leave the server.
- [ ] Secrets masked in logs, transcripts, console, search and errors; tests prove it.
- [ ] Changes audited and visible in history.
- [ ] Standard checks and E2E pass.

## Out of scope

External secret managers (Vault/1Password/SOPS), per-workflow/per-job secret namespaces beyond existing environments and `environment_vars`, MCP/provider credentials (`#17`).

## Dependencies

Independent; coordinates with `#13` for history and `#5`/`#2` for badge/components if UI touches.
```

## Work

L

```text
Secret values stay secret: admin-only environment management, per-key merge with write-only values, redaction in every stored/displayed surface, and audit events
```

### Rework

None.

## Promises

### P1

Outcome

```text
Only repository admins manage environments/secrets: the server enforces RepositoryPolicy::admin on create/update/destroy (a write member gets 403) and the UI gates the controls by can_admin.
```

#### Amendment

None.

### P2

Outcome

```text
Per-key secret management never wipes other keys and never exposes values: the server merges per key (add, set/rotate one value, delete one key, optional plain edit), an empty submit is a no-op, names match env-var format with no duplicates, values are write-only and never sent to the browser, and older encrypted rows keep working.
```

#### Amendment

None.

### P3

Outcome

```text
Secret values are masked in every stored and displayed surface (workflow step output/stream, console runs, agent session lines, search excerpts, stored error/refusal messages, journey/notification summaries), including provider keys, git tokens and mirror tokens, with short/empty values handled safely; tests echo a known secret through each surface and assert the raw value is absent from DB rows and HTTP responses.
```

#### Amendment

None.

### P4

Outcome

```text
Environment and key changes are audited: creating an environment, adding/rotating/deleting a key and retiring an environment each record a history event with names/counts only, the actor and the time, visible in the repository history.
```

#### Amendment

None.

### P5

Outcome

```text
Job/env delivery is preserved: any job can still receive an environment via environment_vars, a deploy job with environment keeps its approval gate, and values are passed only to child jobs as before.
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
A write (non-admin) member posting to /repositories/{id}/environments gets 403 and the deploy-target controls are hidden for non-admins in the UI
```

#### Promises

P1

#### Depends on

None.

#### Slice work

None.

### S2

```text
Posting one key to an existing environment merges it server-side: other keys survive, an empty value submit is a no-op, invalid or duplicate names are refused, and the stored blob stays one encrypted JSON object compatible with older rows
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.

### S3

```text
The repository page lists each environment's variable names with a secret/plain indicator and last-updated metadata, offers add-key, set/rotate (write-only), delete-key and edit-plain actions, and never sends values to the browser
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.

### S4

```text
A known secret echoed through a build step, an agent tool result, a console command and search is stored and returned masked, while provider keys, git tokens and mirror tokens never reach logs or errors, and short/empty secret values mask safely
```

#### Promises

P3

#### Depends on

None.

#### Slice work

None.

### S5

```text
Creating an environment, adding/rotating/deleting a key and retiring an environment each record an audit (journey) event with names/counts only, actor and time, visible in the repository history
```

#### Promises

P4

#### Depends on

None.

#### Slice work

None.

### S6

```text
A job with environment_vars receives its ENV_* values and a deploy job with environment still waits for a person's approval, with values passed only to child jobs as before
```

#### Promises

P5

#### Depends on

None.

#### Slice work

None.
