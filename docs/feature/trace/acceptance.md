# Acceptance brief: trace

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P2

P5

```text
On a commit page in the code browser, a reader sees the change request that landed that commit: the linked CR summary, review/approval evidence, discussion link, and the agent sessions that worked on it; and when a commit did not come from a landed change request, the page says so honestly instead of showing empty or misleading links.
```

```text
The oracle does not see how the commit page looks or how effortless it is to read - only that the linked CR evidence is present, correct, and honestly reported absent when there is no landed CR.
```

yes

None.

None.

#### E2

##### Promises

P3

P6

```text
In the file viewer, the accessible Trace-lines blame view shows each line's author, date, short sha, and commit message from git blame on the selected ref, and every line links to its commit trace; for binary or oversized files the viewer falls back to a concise list of the commits that touched the file.
```

```text
The oracle does not see the blame view's visual polish, hover feel, or animation speed - only that the per-line data is correct, keyboard-reachable, and each line links to the right commit trace, with the fallback shown where blame cannot run.
```

yes

None.

None.

#### E3

##### Promises

P4

P7

```text
Trace views never modify the repository and never hang or expose anything outside it: they behave as read-only, path-safe, timeout-bounded git operations, demonstrated on a real git repository containing a landed change request, blame spanning two commits, and commits not linked to any change request.
```

```text
The oracle does not see the internal policy mechanism behind the views - only its observable effects: path-escape attempts are refused, oversized or slow operations time out instead of hanging, and the repository is left byte-identical after tracing.
```

yes

None.

None.

### Waivers

None.

## Charter

None.

## Examination

None.
