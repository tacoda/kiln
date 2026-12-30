# Product brief: repo\-agent\-credentials

## Request

```text
GitHub issue tacoda/kiln#17: ## Outcome

A repository can own the LLM and tool credentials its workflows and agents use, so every member's agent runs use the team's provider and authenticated MCP servers work; user credentials remain the fallback.

## Why now

Provider settings are per-user only; workflow agent steps use the repository owner's key; MCP servers are `name url` with no auth; there is no test-connection action and stored values are not shown. Review F-20/F-21/S-4/S-5/U-08 remain open.

## Requirements

- **Repository provider** (admin-only in repository settings):
  - Store `provider`, `base_url`, `model`, `api_key` encrypted on the repository (migration); never serialize the key to the browser; show whether set and current base URL/model; allow clearing/replacing the key without wiping other fields.
  - Resolution for a `kiln/agent` workflow step: repository provider credential if set, else the repository owner's credential (current behaviour). For a manually dispatched agent on a change request/build: repository credential if set, else the dispatcher's credential. A workflow step `with.model` overrides the model only.
  - Keep existing Anthropic-compatible-only constraint; base URL honoured as today.
  - "Test connection" action for repo provider (and the user provider in Settings): make a small safe request to verify URL/key/model and report success/failure inline without storing extra data. Handle failures clearly.
- **MCP server authentication**:
  - Extend agent MCP server configuration (Settings and repo config if added) to accept per-server auth (bearer token and/or custom headers) stored encrypted and never shown; UI to set/replace. Keep existing plain `name url` config readable or migrate it.
  - `services/mcp.rs` sends the configured auth on calls; test against a local mock HTTP server asserting headers; auth errors surface as a tool result without leaking the token.
  - Scope: personal MCP servers with auth; OAuth flows are out of scope.
- **Errors/redaction**: provider/MCP keys never appear in logs, agent session errors, or Inertia props; reuse masking.
- Tests: repo provider preferred for workflow agents and dispatches; fallback to user; model override; admin-only changes; stored values/never serialized; test connection success/failure; MCP header sent; old config compatible.

## Acceptance criteria

- [ ] Repository provider configured by an admin is used by workflow agents and dispatches, with documented fallback order.
- [ ] User/repo test connection works and shows stored settings without exposing keys.
- [ ] Authenticated MCP server calls send configured headers; token stays secret.
- [ ] Tests and standard checks pass.

## Out of scope

OpenAI message path (still not implemented), OAuth device/browser flows, per-workflow provider resources, repo-level MCP server catalog (unless chosen as part of this UI; document if added).

## Dependencies

Recommended after `#11` (settings grouping/admin) and `#2` components.
```

## Work

L

```text
A repository can own the LLM and tool credentials its agents use: every member's agent runs use the team's provider and authenticated MCP servers work, with user credentials as the fallback.
```

### Rework

None.

## Promises

### P1

Outcome

```text
A repository admin can configure a repository-level LLM provider (provider, base URL, model, encrypted API key) that workflow agent steps and manually dispatched agents use first, with the user credential as fallback and with.model overriding only the model
```

#### Amendment

None.

### P2

Outcome

```text
Both the repository provider and the user provider have a test-connection action that makes a small safe request and reports success or failure inline without storing extra data
```

#### Amendment

None.

### P3

Outcome

```text
MCP servers can carry per-server auth (bearer token and/or custom headers) stored encrypted and never shown; calls send the configured headers and auth errors surface as tool results without leaking the token
```

#### Amendment

None.

### P4

Outcome

```text
Provider and MCP keys never appear in logs, agent session errors, or Inertia props, and the old plain name-url MCP config stays compatible
```

#### Amendment

None.

### P5

Outcome

```text
P1
```

#### Amendment

None.

### P6

Outcome

```text
P3
```

#### Amendment

None.

### P7

Outcome

```text
P4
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
An MCP server entry can carry a bearer token and/or custom headers, stored encrypted and never shown; agent MCP calls send them and auth failures surface as tool results without the token
```

#### Promises

P6

#### Depends on

None.

#### Slice work

L

```text
Authenticated MCP servers work for every member's agents
```

##### Rework

None.

### S2

```text
A repository admin configures the repository's LLM provider in repository settings; workflow agent steps and dispatched agents resolve the repository credential first, then the user credential, with with.model overriding only the model
```

#### Promises

P5

#### Depends on

None.

#### Slice work

L

```text
Repo-owned provider credentials drive every agent run on the repository
```

##### Rework

None.

### S3

```text
Provider and MCP secrets stay out of logs, session errors and Inertia props; plain name-url MCP config keeps working
```

#### Promises

P7

#### Depends on

None.

#### Slice work

S

```text
Secrets are redacted everywhere and old config stays readable
```

##### Rework

None.

### S4

```text
The user settings page and the repository settings page each offer a test-connection action that verifies URL/key/model with a small safe request and reports inline
```

#### Promises

P2

#### Depends on

None.

#### Slice work

M

```text
Provider connections are verified before they are relied on
```

##### Rework

None.
