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

### E1

not_examined

#### Observations

None.

```text
Landed-CR positive case unobservable within the declared commands: the e2e suite ran once and exited 1 before any change request landed and contains no commit-page CR-link step (O1), and no landed CR existed in the served app during examination; the method's three probing bash calls were spent and observed only the negative half - an unlinked commit's page honestly renders 'not from a landed change request' with props trace={linked:false} (O3). The linked-CR display (CR number/title/state, approvals, discussion link, agent sessions) was therefore never seen, so the row cannot be proven met; nothing observed shows it failing either.

```

#### Waiver

None.

### E2

not_examined

#### Observations

None.

```text
Per-line blame data observed correct on ?trace=1 (author, date, short sha, subject per line, git blame on the selected ref; O4), but the row also requires every line to link to its commit trace and a concise commits-that-touched-the-file fallback for binary/oversized files: no commit URL/href exists in the blame props and the rendered anchors were not captured, the sample repo had a single text commit and no binary or oversized file, the e2e suite failed before covering any of this (O1), and the three-probe budget was exhausted - so the link and fallback parts are unproven, not disproven.

```

#### Waiver

None.

### E3

not_examined

#### Observations

None.

```text
Observable safety effects hold - strangers get 403 and guests are redirected to /login (O5); five path-escape attempts are refused with HTTP 400/409 and no /etc/passwd content leaks; missing ref/sha get clean 409 refusals without hanging (O6) - but the row also claims read-only (repo byte-identical after tracing), timeout-bounded operations, blame never running on binary/oversized paths, and a real-git demonstration with a landed CR and blame across two commits: the suite landed no CR (O1), no binary/oversized file existed, the repo-storage hash could not be taken within the probe budget, and the real-git tests are not a declared suite - so those parts are unproven, not disproven.

```

#### Waiver

None.
