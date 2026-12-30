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
Probe 'kiln route:list' against the built binary: the conflict-resolution server surface is registered among the 114 routes — GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST /change-requests/{id}/rebases, POST .../rebases/continue, POST .../rebases/abort, plus the raw editor routes POST .../files/save and GET .../files/content.

```

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome, npm run test:e2e from the repo root; kept output at scratch/suite-output): conflict-ui.mjs PASSED — worktree edit conflict shown inline as a role=alert with recovery buttons, presence and last-writer info, explicit overwrite confirmation, and the unsaved buffer survives a refused save; responsive-shell.mjs PASSED — one main landmark, skip-to-content link first focusable, keyboard-operable command palette and drawer (ariaModal, labelled input, aria-activedescendant, focus trapped and returned), no horizontal scroll at 390px on every core route including /change-requests/{id}/files; core-loop.mjs FAILED at the refused-dispatch step with 'the entered prompt was lost when the dispatch was refused' (pre-existing on main); suite exit 1, 1 of 3 specs failed.

```

```text
The kept suite output contains no mid-flight rebase scenario: none of the three specs (core-loop, conflict-ui, responsive-shell) drives a conflicting rebase, a per-file resolve, a continue, or an abort — a search of the kept output shows no rebase step at all. So the rebase conflict flow, blocked continue, and abort remain unobservable on the public surface; only the endpoint registration (route:list) is visible.

```

```text
Public README (read in the examination workspace) states the mid-flight rebase waits while the conflicted files are settled in the worktree's editor, then continues and fires checks; a second README section says conflict resolution is editing the file in the editor with git's markers visible and no three-way merge view. The public projection describes the raw-editor path for conflicts, not a guided per-file resolution flow in the Files view.

```

```text
unobservable
```

#### Waiver

None.

### E2

not_examined

#### Observations

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome, npm run test:e2e from the repo root; kept output at scratch/suite-output): conflict-ui.mjs PASSED — worktree edit conflict shown inline as a role=alert with recovery buttons, presence and last-writer info, explicit overwrite confirmation, and the unsaved buffer survives a refused save; responsive-shell.mjs PASSED — one main landmark, skip-to-content link first focusable, keyboard-operable command palette and drawer (ariaModal, labelled input, aria-activedescendant, focus trapped and returned), no horizontal scroll at 390px on every core route including /change-requests/{id}/files; core-loop.mjs FAILED at the refused-dispatch step with 'the entered prompt was lost when the dispatch was refused' (pre-existing on main); suite exit 1, 1 of 3 specs failed.

```

```text
The kept suite output contains no mid-flight rebase scenario: none of the three specs (core-loop, conflict-ui, responsive-shell) drives a conflicting rebase, a per-file resolve, a continue, or an abort — a search of the kept output shows no rebase step at all. So the rebase conflict flow, blocked continue, and abort remain unobservable on the public surface; only the endpoint registration (route:list) is visible.

```

```text
unobservable
```

#### Waiver

None.

### E3

not_examined

#### Observations

```text
Probe 'kiln route:list' against the built binary: the conflict-resolution server surface is registered among the 114 routes — GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST /change-requests/{id}/rebases, POST .../rebases/continue, POST .../rebases/abort, plus the raw editor routes POST .../files/save and GET .../files/content.

```

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome, npm run test:e2e from the repo root; kept output at scratch/suite-output): conflict-ui.mjs PASSED — worktree edit conflict shown inline as a role=alert with recovery buttons, presence and last-writer info, explicit overwrite confirmation, and the unsaved buffer survives a refused save; responsive-shell.mjs PASSED — one main landmark, skip-to-content link first focusable, keyboard-operable command palette and drawer (ariaModal, labelled input, aria-activedescendant, focus trapped and returned), no horizontal scroll at 390px on every core route including /change-requests/{id}/files; core-loop.mjs FAILED at the refused-dispatch step with 'the entered prompt was lost when the dispatch was refused' (pre-existing on main); suite exit 1, 1 of 3 specs failed.

```

```text
The kept suite output contains no mid-flight rebase scenario: none of the three specs (core-loop, conflict-ui, responsive-shell) drives a conflicting rebase, a per-file resolve, a continue, or an abort — a search of the kept output shows no rebase step at all. So the rebase conflict flow, blocked continue, and abort remain unobservable on the public surface; only the endpoint registration (route:list) is visible.

```

```text
Public README (read in the examination workspace) states the mid-flight rebase waits while the conflicted files are settled in the worktree's editor, then continues and fires checks; a second README section says conflict resolution is editing the file in the editor with git's markers visible and no three-way merge view. The public projection describes the raw-editor path for conflicts, not a guided per-file resolution flow in the Files view.

```

```text
unobservable
```

#### Waiver

None.

### E4

met

#### Observations

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome, npm run test:e2e from the repo root; kept output at scratch/suite-output): conflict-ui.mjs PASSED — worktree edit conflict shown inline as a role=alert with recovery buttons, presence and last-writer info, explicit overwrite confirmation, and the unsaved buffer survives a refused save; responsive-shell.mjs PASSED — one main landmark, skip-to-content link first focusable, keyboard-operable command palette and drawer (ariaModal, labelled input, aria-activedescendant, focus trapped and returned), no horizontal scroll at 390px on every core route including /change-requests/{id}/files; core-loop.mjs FAILED at the refused-dispatch step with 'the entered prompt was lost when the dispatch was refused' (pre-existing on main); suite exit 1, 1 of 3 specs failed.

```

### E5

not_examined

#### Observations

```text
Probe 'kiln route:list' against the built binary: the conflict-resolution server surface is registered among the 114 routes — GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST /change-requests/{id}/rebases, POST .../rebases/continue, POST .../rebases/abort, plus the raw editor routes POST .../files/save and GET .../files/content.

```

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome, npm run test:e2e from the repo root; kept output at scratch/suite-output): conflict-ui.mjs PASSED — worktree edit conflict shown inline as a role=alert with recovery buttons, presence and last-writer info, explicit overwrite confirmation, and the unsaved buffer survives a refused save; responsive-shell.mjs PASSED — one main landmark, skip-to-content link first focusable, keyboard-operable command palette and drawer (ariaModal, labelled input, aria-activedescendant, focus trapped and returned), no horizontal scroll at 390px on every core route including /change-requests/{id}/files; core-loop.mjs FAILED at the refused-dispatch step with 'the entered prompt was lost when the dispatch was refused' (pre-existing on main); suite exit 1, 1 of 3 specs failed.

```

```text
The kept suite output contains no mid-flight rebase scenario: none of the three specs (core-loop, conflict-ui, responsive-shell) drives a conflicting rebase, a per-file resolve, a continue, or an abort — a search of the kept output shows no rebase step at all. So the rebase conflict flow, blocked continue, and abort remain unobservable on the public surface; only the endpoint registration (route:list) is visible.

```

```text
Public README (read in the examination workspace) states the mid-flight rebase waits while the conflicted files are settled in the worktree's editor, then continues and fires checks; a second README section says conflict resolution is editing the file in the editor with git's markers visible and no three-way merge view. The public projection describes the raw-editor path for conflicts, not a guided per-file resolution flow in the Files view.

```

```text
unobservable
```

#### Waiver

None.
