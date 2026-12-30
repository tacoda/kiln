# Product brief: agent\-terminal\-outcomes

## Request

```text
GitHub issue tacoda/kiln#21: Agent steps and duty agents: terminal outcomes, no empty change requests. An agent step only succeeds when the session finished successfully; a duty agent opens a change request only when it actually changed files; cancelling a run stops its running agent; runs and change requests link both ways.
```

## Work

L

```text
Duty agents never leave empty CRs (temp branch/worktree cleaned on no-change/failure), agent steps record true terminal outcomes (success/failure/timeout/cancel), cancelling a build or a standalone session cooperatively stops the agent loop and frees queue state, and run/session/CR pages link both ways with cancelled states styled.
```

### Rework

None.

## Promises

### P1

Outcome

```text
Duty agents open a CR only when they changed files
```

#### Amendment

None.

### P2

Outcome

```text
Agent steps record true terminal outcomes
```

#### Amendment

None.

### P3

Outcome

```text
Cancelling a build cancels its in-flight agent sessions (the agent loop checks between LLM turns and tool calls, child processes are terminated, the run is recorded cancelled and locks/queue are freed); a standalone agent session has a cancel action for writers; no session stays running.
```

#### Amendment

None.

### P4

Outcome

```text
Build, agent-session and change-request pages link to each other in both directions, and the cancelled state is styled with the shared StatusBadge components.
```

#### Amendment

None.

### P5

Outcome

```text
Cancelling a build stops its running agents
```

#### Amendment

None.

### P6

Outcome

```text
Standalone cancel action and both-way links with cancelled styling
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
A duty agent files a CR only on real changes and cleans up otherwise
```

#### Promises

P1

P4

#### Depends on

None.

#### Slice work

None.

### S2

```text
Agent steps reach terminal statuses with reasons
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.

### S3

```text
Build cancel stops in-flight agent sessions
```

#### Promises

P5

P3

#### Depends on

None.

#### Slice work

None.

### S4

```text
Standalone session cancel action and two-way links with cancelled styling
```

#### Promises

P6

P3

P4

#### Depends on

None.

#### Slice work

None.
