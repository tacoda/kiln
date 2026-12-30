# Acceptance brief: responsive\-shell

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
At a 390px viewport every read-only core page (Home, Repository, the change-request overview, files, diff and impact pages, Run, Issue, Sessions, Agent session, Search, Notifications, Settings, Auth) is fully readable with no horizontal page scroll; below the md breakpoint the fixed sidebar is replaced by a top bar whose menu button opens a drawer that traps focus, closes on Escape and returns focus to the menu button, and the main content carries no fixed left margin.
```

```text
The oracle sees page-level overflow at the widths it tests: it cannot see code or diff blocks scrolling inside their own container (allowed), behavior on real phone hardware or between 390px and md, or whether every inner widget stacks rather than only the page as a whole.
```

yes

None.

None.

#### E2

##### Promises

P3

```text
Every page exposes exactly one main landmark supplied by the shell, a skip-to-content link that moves focus to the content, visible focus states on interactive elements, a logical heading order on the core pages, and focus lands on the main content after each Inertia navigation where practical.
```

```text
The oracle can count landmarks and sample focus at the moments it asserts: it cannot judge whether moving focus after a navigation was practical in a given case, cannot watch focus visibility continuously, and cannot hear what a screen reader announces.
```

yes

None.

None.

#### E3

##### Promises

P2

```text
The shell always shows where you are and what is waiting: the current section (Home, Search, Sessions, Notifications, Settings) is marked active in the navigation, an unread-notifications count badge reflects the unread count and updates after a read-all or an individual read, and the signed-in user name, email and a sign-out control sit at the bottom of both the sidebar and the drawer.
```

```text
The oracle observes the badge and the account area at sampled moments in one session: it cannot see that the badge is fed by one shared shell value rather than per-page copies, nor unread changes arriving from another session or device in real time.
```

yes

None.

None.

#### E4

##### Promises

P5

```text
npm run test:e2e passes, with Playwright assertions proving: no horizontal overflow at 390px on the core routes, drawer open and close with focus handling, active nav state, the notification badge, the palette keyboard flow, and exactly one main landmark per page.
```

```text
A green suite only sees what its assertions cover: routes, viewport widths and browsers not in the suite, real devices, and un-asserted visual or timing regressions remain unseen, as does any manual exploratory testing.
```

yes

None.

None.

#### E5

##### Promises

P4

```text
The Cmd-K palette behaves as a real dialog: role=dialog with aria-modal and a labelled input, focus trapped inside and returned on close, fully operable by keyboard (arrows to move, Enter to choose, Escape to close), and its destinations include the newly landed ones (new repository, code, history).
```

```text
The oracle can only exercise the destinations that exist at test time and the key paths it scripts: it cannot see destinations that land later, every possible key combination, or pointer and hover behavior (explicitly not required).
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
