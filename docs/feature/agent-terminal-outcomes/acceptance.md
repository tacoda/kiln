# Acceptance brief: agent\-terminal\-outcomes

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

P2

```text
Duty agents open a change request only when their run actually changed files, and every agent step records its true terminal outcome (success, failure, or cancelled) rather than a generic completion.
```

```text
The oracle does not see runs whose session ends without any terminal event (e.g. killed externally), so a step that silently never records an outcome could still go unnoticed; nor can it see whether a no-change run was tempted to open a CR until such a run is observed end-to-end.
```

yes

None.

None.

#### E2

##### Promises

P3

P5

```text
Cancelling a build stops its running agents: the agent loop checks between LLM turns and tool calls, child processes are terminated, the run is recorded cancelled, locks and queue slots are freed, and no session stays running; a standalone agent session also offers writers a cancel action.
```

```text
The oracle cannot see inside an LLM turn that is already in flight at cancel time — cancellation is only observable at the next turn or tool-call boundary, so a turn that never returns is not covered by this promise.
```

yes

None.

None.

#### E3

##### Promises

P4

P6

```text
Build, agent-session and change-request pages link to each other in both directions, the cancelled state is styled with the shared StatusBadge components, and a standalone agent session shows writers a cancel action.
```

```text
The oracle reads data and rendered structure, not visual fidelity — it cannot see whether the cancelled badge is pixel-identical to the shared StatusBadge styling, only that the cancelled state is present and linked.
```

no

None.

None.

### Waivers

None.

## Charter

None.

## Examination

None.
