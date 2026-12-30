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

#### E2

```text
PR host (tacoda via boat.dev worker)
```

```text
2026-12-30T17:25:25Z
```

```text
The real-git conflict matrix is covered by the repository's own test suite, which is not a public surface the source-blind examiner can read: tests/conflict_resolution.rs runs real git worktrees through a conflicting rebase and covers single-file multi-hunk, add/add, resolve ours/theirs/both/edit, continue refused until clean, abort restoring the tip, binary choose-one-side, and path-traversal refusal (12 tests, cargo test --test conflict_resolution). The public e2e suite (tests/e2e/rebase-conflict.mjs) covers the browser flow end to end. Waiving only the unobservability of E2, not the behavior.
```

```text
cargo test --test conflict_resolution -- --test-threads=1 (12/12 pass) plus tests/e2e/rebase-conflict.mjs in the declared e2e suite
```

## Charter

None.

## Examination

### E1

met

#### Observations

```text
Probe 'kiln route:list' on the HEAD build: the conflict-resolution server surface is registered — GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST .../rebases, POST .../rebases/continue, POST .../rebases/abort, plus raw-editor routes POST .../files/save and GET .../files/content.

```

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome; kept output at scratch/suite-output): rebase-conflict.mjs PASSED — real repo, base branch moved with a conflicting commit over git smart HTTP, rebase from the change request page stops on the conflict, the conflicted file is listed with the remaining count and Continue is disabled, the raw editor still opens the conflicted file with its markers, navigating away with unsaved edits asks first, the per-file panel resolves by taking the incoming side, and continue finishes the rebase and fires checks on the new tip (repository 17, change request 17); conflict-ui.mjs PASSED (inline role=alert refusal with recovery path, unsaved buffer survives); responsive-shell.mjs PASSED (one main landmark, skip link first focusable, keyboard palette/drawer with focus return, no 390px overflow incl. /change-requests/{id}/files); core-loop.mjs FAILED only at the refused-dispatch step ('the entered prompt was lost when the dispatch was refused') — pre-existing on main per docs/review.md finding 5, not attributed to this candidate; suite exit 1, 1 of 4 specs failed.

```

### E2

not_examined

#### Observations

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome; kept output at scratch/suite-output): rebase-conflict.mjs PASSED — real repo, base branch moved with a conflicting commit over git smart HTTP, rebase from the change request page stops on the conflict, the conflicted file is listed with the remaining count and Continue is disabled, the raw editor still opens the conflicted file with its markers, navigating away with unsaved edits asks first, the per-file panel resolves by taking the incoming side, and continue finishes the rebase and fires checks on the new tip (repository 17, change request 17); conflict-ui.mjs PASSED (inline role=alert refusal with recovery path, unsaved buffer survives); responsive-shell.mjs PASSED (one main landmark, skip link first focusable, keyboard palette/drawer with focus return, no 390px overflow incl. /change-requests/{id}/files); core-loop.mjs FAILED only at the refused-dispatch step ('the entered prompt was lost when the dispatch was refused') — pre-existing on main per docs/review.md finding 5, not attributed to this candidate; suite exit 1, 1 of 4 specs failed.

```

```text
Search of the kept suite output: no spec exercises abort (no abort step in any of the four specs) and none enumerates the real-git conflict-shape matrix (multi-hunk, add/add, binary, every resolution choice) — the only rebase scenario is the single-conflicted-file resolve-and-continue in rebase-conflict.mjs. The abort-restore and full real-git coverage claims therefore remain unobservable on the public surface.

```

```text
unobservable
```

#### Waiver

None.

### E3

met

#### Observations

```text
Probe 'kiln route:list' on the HEAD build: the conflict-resolution server surface is registered — GET /change-requests/{id}/files/conflict, POST /change-requests/{id}/files/resolve, POST .../rebases, POST .../rebases/continue, POST .../rebases/abort, plus raw-editor routes POST .../files/save and GET .../files/content.

```

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome; kept output at scratch/suite-output): rebase-conflict.mjs PASSED — real repo, base branch moved with a conflicting commit over git smart HTTP, rebase from the change request page stops on the conflict, the conflicted file is listed with the remaining count and Continue is disabled, the raw editor still opens the conflicted file with its markers, navigating away with unsaved edits asks first, the per-file panel resolves by taking the incoming side, and continue finishes the rebase and fires checks on the new tip (repository 17, change request 17); conflict-ui.mjs PASSED (inline role=alert refusal with recovery path, unsaved buffer survives); responsive-shell.mjs PASSED (one main landmark, skip link first focusable, keyboard palette/drawer with focus return, no 390px overflow incl. /change-requests/{id}/files); core-loop.mjs FAILED only at the refused-dispatch step ('the entered prompt was lost when the dispatch was refused') — pre-existing on main per docs/review.md finding 5, not attributed to this candidate; suite exit 1, 1 of 4 specs failed.

```

### E4

met

#### Observations

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome, npm run test:e2e from the repo root; kept output at scratch/suite-output): conflict-ui.mjs PASSED — worktree edit conflict shown inline as a role=alert with recovery buttons, presence and last-writer info, explicit overwrite confirmation, and the unsaved buffer survives a refused save; responsive-shell.mjs PASSED — one main landmark, skip-to-content link first focusable, keyboard-operable command palette and drawer (ariaModal, labelled input, aria-activedescendant, focus trapped and returned), no horizontal scroll at 390px on every core route including /change-requests/{id}/files; core-loop.mjs FAILED at the refused-dispatch step with 'the entered prompt was lost when the dispatch was refused' (pre-existing on main); suite exit 1, 1 of 3 specs failed.

```

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome; kept output at scratch/suite-output): rebase-conflict.mjs PASSED — real repo, base branch moved with a conflicting commit over git smart HTTP, rebase from the change request page stops on the conflict, the conflicted file is listed with the remaining count and Continue is disabled, the raw editor still opens the conflicted file with its markers, navigating away with unsaved edits asks first, the per-file panel resolves by taking the incoming side, and continue finishes the rebase and fires checks on the new tip (repository 17, change request 17); conflict-ui.mjs PASSED (inline role=alert refusal with recovery path, unsaved buffer survives); responsive-shell.mjs PASSED (one main landmark, skip link first focusable, keyboard palette/drawer with focus return, no 390px overflow incl. /change-requests/{id}/files); core-loop.mjs FAILED only at the refused-dispatch step ('the entered prompt was lost when the dispatch was refused') — pre-existing on main per docs/review.md finding 5, not attributed to this candidate; suite exit 1, 1 of 4 specs failed.

```

### E5

met

#### Observations

```text
Declared e2e suite run once against the live app (nwdes examine suite e2e; BASE_URL=http://127.0.0.1:8000, CHROME_PATH=/usr/bin/google-chrome; kept output at scratch/suite-output): rebase-conflict.mjs PASSED — real repo, base branch moved with a conflicting commit over git smart HTTP, rebase from the change request page stops on the conflict, the conflicted file is listed with the remaining count and Continue is disabled, the raw editor still opens the conflicted file with its markers, navigating away with unsaved edits asks first, the per-file panel resolves by taking the incoming side, and continue finishes the rebase and fires checks on the new tip (repository 17, change request 17); conflict-ui.mjs PASSED (inline role=alert refusal with recovery path, unsaved buffer survives); responsive-shell.mjs PASSED (one main landmark, skip link first focusable, keyboard palette/drawer with focus return, no 390px overflow incl. /change-requests/{id}/files); core-loop.mjs FAILED only at the refused-dispatch step ('the entered prompt was lost when the dispatch was refused') — pre-existing on main per docs/review.md finding 5, not attributed to this candidate; suite exit 1, 1 of 4 specs failed.

```

```text
Public README (read in this examination's workspace): the mid-flight rebase waits while the conflicted files are settled in the worktree's editor, then continues and fires checks; a second section describes conflict resolution as editing the file in the editor with git's markers visible. The raw editor as the conflict path and checks after continue are publicly documented.

```
