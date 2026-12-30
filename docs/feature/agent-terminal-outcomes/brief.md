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
A duty agent (kiln/agent step with file=true) opens a change request only when it actually changed files; a run with no changes or a failure removes its temp branch and worktree, opens no change request, and the step output states the reason.
```

#### Amendment

None.

### P2

Outcome

```text
An agent step stays running until a terminal status and records success, failure, timeout or cancellation with its reason on the step; required-step semantics are unchanged.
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

## Scope

None.

## Decisions

None.

## Journey

None.

## Slices

### S1

```text
A duty agent that changes files files its work as a change request from a temp branch cut from the default branch, with commit, fired checks and two-way links between the run page and the CR; a duty agent with no changes or a failure cleans up its temp branch/worktree and opens no CR, stating the reason in the step output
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
An agent step runs until a terminal status; success, failure, timeout and cancellation are recorded with their reason on the step and the run, and required-step semantics stay
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.

### S3

```text
Cancelling a build cooperatively stops its in-flight agent sessions between LLM turns, tool calls and running commands (child processes terminated), records cancelled, and frees the lock/queue
```

#### Promises

P3

#### Depends on

None.

#### Slice work

None.

### S4

```text
A standalone agent session page has a cancel action for users with write permission; agent run lists filter by cancelled and the cancelled state is styled with StatusBadge across session, build and CR pages
```

#### Promises

P3

P4

#### Depends on

None.

#### Slice work

None.
