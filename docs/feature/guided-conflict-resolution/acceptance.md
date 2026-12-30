# Acceptance brief: guided\-conflict\-resolution

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P2

P7

```text
While a rebase is mid-flight, opening the change request and its Files view lists the conflicted paths with a per-file resolution flow; continue is blocked until all files are resolved and clean, abort restores the prior state, and checks fire after continue.
```

```text
No public evidence yet that continue stays blocked until every conflicted file is resolved and marker-free, that abort restores state, and that checks fire after a clean continue.
```

yes

yes

None.

#### E2

##### Promises

P3

P6

```text
In a real git worktree with a conflicted rebase, the conflict-resolution flow and continue/abort are exercised end to end, and the covered conflict shapes include single-file multi-hunk, add/add, every resolution choice, continue only when clean, abort, and binary conflicts.
```

```text
No public evidence yet that real-git runs exercise the conflict-resolution flow and continue/abort across all the promised conflict shapes (multi-hunk, add/add, each resolution choice, clean-only continue, abort, binary).
```

yes

yes

None.

#### E3

##### Promises

P1

P5

```text
A conflicted rebase on a change request is resolved entirely in the browser: per file the person chooses one of the offered resolutions or edits the content, then continues the rebase — no hand-editing git conflict markers.
```

```text
No public evidence yet that every resolution choice offered in the per-file flow works in the browser and that the rebase can be continued to completion afterwards without hand-editing conflict markers.
```

yes

yes

None.

#### E4

##### Promises

P4

P8

```text
The conflict-resolution UI meets accessibility basics: controls are labelled and keyboard reachable, with inline errors.
```

```text
No public evidence yet that the conflict UI's controls are properly labelled and keyboard reachable and that errors are announced inline.
```

no

yes

None.

#### E5

##### Promises

P4

```text
The raw text editor stays available on conflicted files as an advanced fallback, and navigating away mid-edit warns instead of silently losing the person's content.
```

```text
No public evidence yet that the plain text editor remains reachable on conflicted files and that leaving the page mid-edit prompts a warning instead of dropping unsaved content.
```

yes

yes

None.

### Waivers

None.

## Charter

None.

## Examination

### E1

not_examined

#### Observations

```text
Public probe of the built app (kiln route:list) lists the registered web routes, including GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST /change-requests/{id}/rebases/continue, POST /change-requests/{id}/rebases/abort, plus the raw editor routes /files/save and /files/content — the conflict-resolution server surface is registered in the shipped binary.
```

```text
The declared e2e suite was run once (npm run test:e2e with DATABASE_URL unset, CHROME_PATH and BASE_URL supplied): all 3 specs failed at page.goto with net::ERR_CONNECTION_REFUSED against BASE_URL — the suite drives a kiln app that must already be serving at BASE_URL, no server is running, and the suite does not start one itself; kept output is in the workspace scratch under suite-output.

```

```text
With DATABASE_URL unset, the probe 'kiln migrate:status' cannot acquire a database connection (password authentication failed for user postgres), so the database-backed app cannot be serving in this environment — the app the e2e suite drives is not available here.

```

```text
The public README states that a conflicted rebase waits mid-flight while the conflicted files are settled in the worktree's editor, then continues and fires checks; the public projection (README.md, docs/plan.md, docs/review.md, the other features' briefs and acceptance docs) contains no description of a guided per-file resolution flow (choose a side per file or edit, then continue) in the Files view, so that promised flow is not observable in this public-only workspace.

```

```text
unobservable — the Files-view conflict list, continue blocked until all files are resolved and clean, restoring abort, and checks after continue all run in the serving app; here the e2e suite cannot reach any app (O3, O4), and the public surface shows only the registered routes (O1) and the README's settle-in-the-editor wording (O5).

```

#### Waiver

None.

### E2

not_examined

#### Observations

```text
The declared e2e suite was run once (npm run test:e2e with DATABASE_URL unset, CHROME_PATH and BASE_URL supplied): all 3 specs failed at page.goto with net::ERR_CONNECTION_REFUSED against BASE_URL — the suite drives a kiln app that must already be serving at BASE_URL, no server is running, and the suite does not start one itself; kept output is in the workspace scratch under suite-output.

```

```text
With DATABASE_URL unset, the probe 'kiln migrate:status' cannot acquire a database connection (password authentication failed for user postgres), so the database-backed app cannot be serving in this environment — the app the e2e suite drives is not available here.

```

```text
The public README states that a conflicted rebase waits mid-flight while the conflicted files are settled in the worktree's editor, then continues and fires checks; the public projection (README.md, docs/plan.md, docs/review.md, the other features' briefs and acceptance docs) contains no description of a guided per-file resolution flow (choose a side per file or edit, then continue) in the Files view, so that promised flow is not observable in this public-only workspace.

```

```text
unobservable — real-git coverage of the conflict shapes is exposed on no public surface; the only executable public evidence is the declared kiln command and the e2e suite, and the suite cannot run without the serving database-backed app (O3, O4).

```

#### Waiver

None.

### E3

not_examined

#### Observations

```text
Public probe of the built app (kiln route:list) lists the registered web routes, including GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST /change-requests/{id}/rebases/continue, POST /change-requests/{id}/rebases/abort, plus the raw editor routes /files/save and /files/content — the conflict-resolution server surface is registered in the shipped binary.
```

```text
The declared e2e suite was run once (npm run test:e2e with DATABASE_URL unset, CHROME_PATH and BASE_URL supplied): all 3 specs failed at page.goto with net::ERR_CONNECTION_REFUSED against BASE_URL — the suite drives a kiln app that must already be serving at BASE_URL, no server is running, and the suite does not start one itself; kept output is in the workspace scratch under suite-output.

```

```text
With DATABASE_URL unset, the probe 'kiln migrate:status' cannot acquire a database connection (password authentication failed for user postgres), so the database-backed app cannot be serving in this environment — the app the e2e suite drives is not available here.

```

```text
The public README states that a conflicted rebase waits mid-flight while the conflicted files are settled in the worktree's editor, then continues and fires checks; the public projection (README.md, docs/plan.md, docs/review.md, the other features' briefs and acceptance docs) contains no description of a guided per-file resolution flow (choose a side per file or edit, then continue) in the Files view, so that promised flow is not observable in this public-only workspace.

```

```text
unobservable — the guided per-file resolution flow and continue run in the browser against the serving app; the e2e suite got connection-refused against BASE_URL (O3) and no database-backed app can run here (O4); the public projection only registers the endpoints (O1) and does not describe the guided flow (O5).

```

#### Waiver

None.

### E4

not_examined

#### Observations

```text
The declared e2e suite was run once (npm run test:e2e with DATABASE_URL unset, CHROME_PATH and BASE_URL supplied): all 3 specs failed at page.goto with net::ERR_CONNECTION_REFUSED against BASE_URL — the suite drives a kiln app that must already be serving at BASE_URL, no server is running, and the suite does not start one itself; kept output is in the workspace scratch under suite-output.

```

```text
With DATABASE_URL unset, the probe 'kiln migrate:status' cannot acquire a database connection (password authentication failed for user postgres), so the database-backed app cannot be serving in this environment — the app the e2e suite drives is not available here.

```

```text
unobservable — labelled, keyboard-reachable controls with inline errors are browser UI facts; the e2e suite that observes them cannot reach a serving app in this environment (O3, O4).

```

#### Waiver

None.

### E5

not_examined

#### Observations

```text
Public probe of the built app (kiln route:list) lists the registered web routes, including GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST /change-requests/{id}/rebases/continue, POST /change-requests/{id}/rebases/abort, plus the raw editor routes /files/save and /files/content — the conflict-resolution server surface is registered in the shipped binary.
```

```text
The declared e2e suite was run once (npm run test:e2e with DATABASE_URL unset, CHROME_PATH and BASE_URL supplied): all 3 specs failed at page.goto with net::ERR_CONNECTION_REFUSED against BASE_URL — the suite drives a kiln app that must already be serving at BASE_URL, no server is running, and the suite does not start one itself; kept output is in the workspace scratch under suite-output.

```

```text
With DATABASE_URL unset, the probe 'kiln migrate:status' cannot acquire a database connection (password authentication failed for user postgres), so the database-backed app cannot be serving in this environment — the app the e2e suite drives is not available here.

```

```text
The public README states that a conflicted rebase waits mid-flight while the conflicted files are settled in the worktree's editor, then continues and fires checks; the public projection (README.md, docs/plan.md, docs/review.md, the other features' briefs and acceptance docs) contains no description of a guided per-file resolution flow (choose a side per file or edit, then continue) in the Files view, so that promised flow is not observable in this public-only workspace.

```

```text
unobservable as a whole — the raw editor fallback is publicly indicated (registered save/content routes O1, README editor wording O5), but the navigate-away-mid-edit warning is a browser-only fact and the e2e suite cannot reach a serving app here (O3, O4).

```

#### Waiver

None.
