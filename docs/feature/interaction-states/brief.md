# Product brief: interaction\-states

## Request

```text
GitHub issue tacoda/kiln#6 — Interaction states: inline refusals, confirmations, loading, and unsaved guards.

## Outcome

Failed actions keep the user on the page with their input intact and an actionable message; destructive actions ask first; loading, empty and unsaved states are honest; inner errors and filesystem paths never leak.

## Why now

Refusals (land, approve, dispatch, rebase, save, environment/mirror/member operations) navigate to a full-page error and lose context; some errors leak absolute paths or are uppercased; destructive actions use bare `window.confirm` or none; the editor has no unsaved guard when switching files; double submits and stale loading states are possible. Review findings U-08, U-09, U-10, team finding 9, solo finding 9 and E-8 error handling remain open.

## Requirements

- Inline refusals: actions that are expected to fail with a user-fixable reason (landing without evidence, stale approval, dispatch without a provider, rebase conflict state, save/rename/delete failures, workflow validation, environment/mirror/member forms, workflow run validation) redirect back to the originating page with a flash error shown inline beside the action/form. Preserve entered input. Keep dedicated 403/404/500 pages for direct navigation.
- Error pages and messages: human-size sentences (no uppercase transformations), a contextual next-step link (e.g., back to the change request, not always Settings), never show absolute filesystem paths or raw OS/DB errors; log the detail server-side and show a short reference. 500s must not leak internals.
- Confirmations: replace browser `confirm()` and unconfirmed destructive forms with the shared accessible ConfirmDialog for at least: close change request, delete file, retire environment, delete/disable mirror, remove member, delete skill/plugin, replace git token, delete repository, cancel a run. Text names the exact consequence and whether it can be undone.
- Loading and submissions: show a navigation progress indicator; every submit button disables and shows processing while in flight; no double submits; pages should render a loading state rather than blank when live props have not arrived; failures of background refreshes do not blank the page silently.
- Unsaved guard in Files editor: browser `beforeunload` and in-app file switch/tab change when dirty; explicit "unsaved" indicator; after save it clears; failed content fetch shows an error with retry instead of a blank editor.
- Tests: refusal stays on page with message and preserved input (at least dispatch-provider, land-stale, save failure); confirm dialog keyboard/focus; unsaved guard navigation; 500 page hides a temporary absolute path; E2E adapted.

## Acceptance criteria

- [ ] Call-out flows land back on their page with an inline message and no lost input.
- [ ] Destructive actions use the accessible dialog; no `window.confirm` remains.
- [ ] Loading/processing/empty/error states are distinct; no double-submit; unsaved guard works.
- [ ] Error pages never expose absolute paths or internal messages.
- [ ] Tests and E2E pass.

## Out of scope

Transactional conflict detection in the editor (separate worktree-safety issue), optimistic updates, new features.

## Dependencies

Uses the components from `#2`.
```

## Work

L

```text
Failed actions keep the user on the page with input intact and an actionable inline message; destructive actions ask via the accessible ConfirmDialog; loading/processing/empty/error states are distinct with no double submits; the Files editor guards unsaved changes; error pages never leak paths or internals.
```

### Rework

None.

## Promises

### P1

Outcome

```text
Failed actions (land, approve, dispatch, rebase, save/rename/delete, workflow/environment/mirror/member forms, workflow run validation) redirect back to the originating page with an inline flash error and preserved input; dedicated 403/404/500 pages remain for direct navigation.
```

#### Amendment

None.

### P2

Outcome

```text
Destructive actions (close change request, delete file, retire environment, delete/disable mirror, remove member, delete skill/plugin, replace git token, delete repository, cancel a run) use the shared accessible ConfirmDialog; no window.confirm remains.
```

#### Amendment

None.

### P3

Outcome

```text
Loading, processing, empty and error states are distinct: navigation progress indicator, submit buttons disable and show processing in flight, no double submits, pages render a loading state instead of blank, background refresh failures never blank the page silently.
```

#### Amendment

None.

### P4

Outcome

```text
The Files editor guards unsaved changes: beforeunload and in-app file/tab switch when dirty, an explicit unsaved indicator that clears after save, and a failed content fetch shows an error with retry instead of a blank editor.
```

#### Amendment

None.

### P5

Outcome

```text
Error pages and messages are human-size (no uppercase), give a contextual next-step link, and never expose absolute filesystem paths or raw OS/DB errors; 500s show a generic message with a server-side logged reference.
```

#### Amendment

None.

### P6

Outcome

```text
P1
```

#### Amendment

None.

### P7

Outcome

```text
P2
```

#### Amendment

None.

### P8

Outcome

```text
P3
```

#### Amendment

None.

### P9

Outcome

```text
P4
```

#### Amendment

None.

### P10

Outcome

```text
P5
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
A refused action on an Inertia visit redirects back to the originating page with the reason in flash data and the submitted input preserved
```

#### Promises

P6

#### Depends on

None.

#### Slice work

M

```text
Refusals land inline with context preserved
```

##### Rework

None.

### S2

```text
Destructive actions ask through the shared accessible ConfirmDialog naming the exact consequence; no bare confirm() remains
```

#### Promises

P7

#### Depends on

None.

#### Slice work

M

```text
Confirmations are accessible and explicit
```

##### Rework

None.

### S3

```text
Submit buttons disable and show processing while in flight; pages show loading states instead of blank; failed background refreshes keep the page and say so
```

#### Promises

P8

#### Depends on

None.

#### Slice work

S

```text
Honest loading and processing states
```

##### Rework

None.

### S4

```text
The Files editor guards unsaved changes on file switch, tab navigation and page unload; the indicator clears on save; a failed fetch offers retry
```

#### Promises

P9

#### Depends on

None.

#### Slice work

M

```text
Unsaved-work guard in the editor
```

##### Rework

None.

### S5

```text
Error pages render human-size messages with a contextual next-step link and never expose absolute paths or internals, including 500s in debug mode
```

#### Promises

P10

#### Depends on

None.

#### Slice work

S

```text
Error pages never leak internals
```

##### Rework

None.
