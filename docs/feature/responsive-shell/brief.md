# Product brief: responsive\-shell

## Request

```text
Responsive app shell and accessible navigation (GitHub issue tacoda/kiln#5)

## Outcome

kiln can be read and navigated from a phone (read-only) and by keyboard/screen reader without horizontal scrolling, and the shell shows where you are and what is waiting for you.

## Why now

The fixed 224px sidebar and `ml-56` content overflow every page at 390px. There is no active navigation state, no unread indicator, duplicate `<main>` landmarks, and the palette has no dialog focus management. Plan R8, D12, U-02 and U-03 remain open.

## Requirements

- Shell breakpoint: below `md`, the sidebar collapses to a top bar with a menu button that opens a drawer (focus trap, Escape closes, focus returns). Main content has no fixed left margin. Grids and flex rows use `min-w-0`/stacking so pages do not force horizontal overflow. Read-only views of Home, Repository, CR Overview, Files (view), Diff, Impact, Run, Issue, Sessions, Agent session, Search, Notifications, Settings and Auth fit 390px without horizontal page scroll; code/diff blocks may scroll inside their own container. Editing on a phone is not required; show a clear note only where needed.
- Navigation: active state for Home, Search, Sessions, Notifications, Settings; unread notifications count badge in the shell (shared prop; updates after read-all/individual read); user name/email/sign-out at the bottom of the drawer/sidebar.
- Accessibility landmarks: exactly one `<main>` per document (shell provides it; remove page-level `<main>` wrappers), skip-to-content link, visible focus states, logical heading order on core pages, focus moves to the main heading/content after Inertia navigation where practical.
- ⌘K palette: proper dialog semantics (role, aria-modal, labelled input), focus trap/return, includes new destinations as they land (new repository, code, history), arrow/Enter/Escape fully keyboard operable; no mouse-only hover selection state required.
- Tests: Playwright (or a documented script) asserts no horizontal page overflow at 390px on the core routes; drawer opens/closes; active nav; notification badge; palette keyboard flow; one `<main>` per page.

## Acceptance criteria

- [ ] 390px read-only core pages have no horizontal scroll.
- [ ] Drawer works with keyboard and touch; focus handled.
- [ ] Active nav, unread badge, skip link, single main; palette accessible.
- [ ] `npm run test:e2e` passes with updated flows.

## Out of scope

Mobile editing, visual tokens/components (`#2`), new pages/features.

## Dependencies

Recommended after `#2`.
```

## Work

L

```text
Kiln is readable and navigable on a phone (read-only) and by keyboard/screen reader: no horizontal scroll at 390px, one main landmark, active nav, unread badge, accessible command palette
```

### Rework

None.

## Promises

### P1

Outcome

```text
Read-only core pages (Home, Repository, CR Overview/Files/Diff/Impact, Run, Issue, Sessions, Agent session, Search, Notifications, Settings, Auth) fit 390px with no horizontal page scroll; below md the sidebar collapses to a top bar whose menu button opens a drawer (focus trap, Escape closes, focus returns to the button), and main content has no fixed left margin
```

#### Amendment

None.

### P2

Outcome

```text
The shell shows where you are and what is waiting: active nav state for Home, Search, Sessions, Notifications and Settings; an unread-notifications count badge in the shell (shared prop) that updates after read-all or an individual read; user name/email/sign-out at the bottom of the sidebar and drawer
```

#### Amendment

None.

### P3

Outcome

```text
Every document has exactly one main landmark provided by the shell (page-level main wrappers removed), a skip-to-content link, visible focus states, logical heading order on core pages, and focus moves to the main content after Inertia navigation where practical
```

#### Amendment

None.

### P4

Outcome

```text
The Cmd-K palette is a proper dialog (role=dialog, aria-modal=true, labelled input) with focus trap and focus return, fully keyboard operable with arrows/Enter/Escape, and includes new destinations as they land (new repository, code, history)
```

#### Amendment

None.

### P5

Outcome

```text
npm run test:e2e passes with Playwright assertions: no horizontal overflow at 390px on the core routes, drawer opens/closes with focus handling, active nav state, notification badge, palette keyboard flow, and exactly one main main landmark per page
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
At 390px the shell shows a top bar with a menu button instead of the fixed 224px sidebar; the button opens a drawer (focus trap, Escape closes, focus returns); main content has no fixed left margin; the document has exactly one main landmark and a skip-to-content link
```

#### Promises

P1

P3

#### Depends on

None.

#### Slice work

L

```text
Phone-readable shell skeleton with correct landmarks
```

##### Rework

None.

### S2

```text
The shell nav marks the current section active (Home, Search, Sessions, Notifications, Settings), shows an unread-notifications count badge that updates after read-all or an individual read, and shows user name/email/sign-out at the bottom of the sidebar/drawer
```

#### Promises

P2

#### Depends on

S1

#### Slice work

M

```text
Shell shows where you are and what is waiting
```

##### Rework

None.

### S3

```text
Cmd-K opens the palette as a proper dialog (role, aria-modal, labelled input) with the focus trapped inside, Escape closes it and focus returns, and arrows/Enter/Escape operate it fully by keyboard including new destinations (new repository, code, history)
```

#### Promises

P4

#### Depends on

S1

#### Slice work

M

```text
Keyboard-operable command palette
```

##### Rework

None.

### S4

```text
Every read-only core route (Home, Repository, CR Overview/Files/Diff/Impact, Run, Issue, Sessions, Agent session, Search, Notifications, Settings, Auth) renders at 390px with no horizontal page scroll; grids and flex rows use min-w-0/stacking; code and diff blocks scroll only inside their own container
```

#### Promises

P1

#### Depends on

S1

#### Slice work

L

```text
No horizontal scroll at 390px on core pages
```

##### Rework

None.

### S5

```text
npm run test:e2e runs the Playwright suite that asserts 390px no-overflow on core routes, drawer open/close with focus handling, active nav, unread badge, palette keyboard flow and one main per page, and the suite passes
```

#### Promises

P5

#### Depends on

S1

S2

S3

S4

#### Slice work

M

```text
Executable acceptance for the responsive, accessible shell
```

##### Rework

None.
