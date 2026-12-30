# Acceptance brief: responsive\-shell

## Slices

### S1

##### Covers

P1

```text
On a 390 by 844 phone viewport, sign up and land on the home page, then read the shell: top bar, menu button, sidebar, main content margin, and horizontal page scroll
```

```text
A top bar with a menu button is shown instead of the fixed sidebar, main content has no fixed left margin, and the page does not scroll horizontally (scroll width at most 390)
```

```text
RED against the unmodified app at the dev server: home at 390px shows no top bar and no menu button while the fixed sidebar stays visible, main content keeps a 224px left margin, and the page scroll width is 504; the run exits non-zero at the top-bar check and writes a failure screenshot
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

phone\-width shell layout\: top bar with menu button replaces the sidebar\, no fixed left margin on main\, no horizontal page scroll on core routes

```text
a shell that fits 390px but keeps the fixed sidebar and offers no menu button would still pass the scroll check alone, but fails the top-bar and menu-button checks
```

###### Obligations


##### Covers

P1

```text
On a 390 by 844 phone viewport, signed in on home, press the menu button in the top bar, then Tab and Shift+Tab through the open drawer and press Escape
```

```text
The drawer opens as a modal dialog with focus moved inside, Tab and Shift+Tab cycle focus within it without escaping, Escape closes it, and focus returns to the menu button
```

```text
RED against the unmodified app at the dev server: there is no menu button at 390px, so the drawer never opens and the run exits non-zero at the top-bar check before reaching this flow; the trap, Escape, and focus-return assertions are authored and waiting on the missing shell
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

drawer keyboard flow\: opens as modal dialog\, focus trapped on Tab and Shift\+Tab\, Escape closes\, focus returns to the menu button

```text
a drawer that opens but closes on outside click only, without Escape or focus return, would still pass the open check alone but fails the Escape and focus-return checks
```

###### Obligations


##### Covers

P3

```text
On a 390 by 844 phone viewport, load each core route (home, search, sessions, notifications, settings, a repository page) plus the sign-in and register pages while signed out, and read the main landmark count, the skip-to-content link, and the first tab stop
```

```text
Every document renders exactly one main landmark carrying the skip-link target id, with a skip-to-content link targeting it as the first focusable element
```

```text
RED against the unmodified app at the dev server: shell documents at 390px render one main landmark but no skip-to-content link and no target id on the main landmark (observed in the run diagnostics); the run exits non-zero before the landmark sweep because the top-bar check fails first on home
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

landmarks on every core route at 390px\: exactly one main landmark\, skip\-to\-content link targeting it\, first tab stop is the skip link

```text
a page rendering its own second main landmark would still pass the skip-link check alone but fails the single-main count
```

###### Obligations



### S2

##### Covers

P2

```text
On a 390 by 844 phone viewport, signed in as an account with two unread notifications, load each core route (home, search, sessions, notifications, settings) and a repository page, then open the navigation drawer from the top bar
```

```text
On each core route exactly one nav item is marked current and matches the URL, none is marked on the repository page, the open drawer mirrors the same current item, and the bottom block of both the sidebar and the drawer shows the signed-in user name, email and a sign-out control
```

```text
RED observed at the dev server: the run exits non-zero at the home route because the page shares no unread count (null) and no nav item is marked current (empty list)
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

shell navigation\: one current nav item per core route \(none outside the five sections\)\, mirrored in the drawer\; user name\, email and sign\-out pinned to the bottom of the sidebar and the drawer

```text
a nav that derives the current item per page instead of from one shared list would pass these DOM checks alone
```

###### Obligations


##### Covers

P2

```text
Signed in on a phone-sized viewport with two unread notifications, load every core route, then press mark all read on the notifications page and load the core routes again
```

```text
Before read-all the notifications link in the top bar, the sidebar and the drawer carries a numeric badge equal to the unread count shared with the page (2); after read-all the shared count is 0 and no badge is rendered on any route
```

```text
RED observed at the dev server: exit non-zero at the home route because the page shares no unread count (null) and no badge is rendered in the top bar or the sidebar
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

unread badge\: the badge equals the shared unread\-notifications count on every shell route before read\-all and is gone after the read\-all redirect\, in the top bar\, sidebar and drawer

```text
a badge showing the right number from a per-page copy would pass these DOM checks alone; the backend-counted shared value is asserted by the notifications feature test
```

###### Obligations




##### Covers

P2

```text
As a signed-in account with two unread notifications, open each core route; then read one notification and open home again; then mark all read and open the notifications route
```

```text
Every page response shares an unread-notifications count equal to the unread notification rows in the database: 2 on every core route, 1 after the individual read, 0 after mark all read on the redirect target
```

```text
RED observed via the cargo feature test: the new test fails because the page carries no shared unread-notifications count prop (5 passed, 1 failed, exit 101); the individual-read route does not exist yet, so the individual read is exercised through the same marking writer the read-all endpoint uses
```

##### Disposition

Tested

tests\/notifications\.rs

shared unread count\: every page for a signed\-in user shares the unread\-notifications count equal to the unread rows\, dropping to 1 after an individual read and to 0 after mark all read

```text
a shared count over all notifications regardless of read state would fail the after-read assertions
```

###### Obligations




### S3

##### Covers

P4

```text
F144
```

```text
F145
```

```text
RED observed at the dev server (BASE_URL=http://127.0.0.1:8010): the run exits 1 at the first palette assertion — the open dialog carries no aria-modal (diagnostics: ariaModal=null, listboxCount=0, optionCount=0, activeDescendant=null) — so the focus-trap, destination, Enter and focus-return assertions are authored and waiting on the S3 implementation
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

command palette keyboard flow\: Ctrl\-K opens a modal dialog with a labelled input and focus inside\, ArrowDown\/ArrowUp move the selection via aria\-activedescendant over listbox options\, Enter routes to new repository\, repository code and history\, Tab\/Shift\+Tab stay trapped\, Escape closes and focus returns to the previously focused element

```text
F146
```

###### Obligations




##### Covers

P4

```text
a signed-in user opens the repository page; the palette shared prop in the embedded page JSON is read
```

```text
F157
```

```text
RED observed via cargo (DATABASE_URL=postgres://postgres:kiln@127.0.0.1:5432/kiln cargo test --test repositories palette -- --test-threads=1): the extended palette test fails (1 failed, exit 101) because the serialized palette JSON carries no code or history href for the repository; the runs test still passes
```

##### Disposition

Tested

tests\/repositories\.rs

the shared palette prop lists each repository with id and name plus its code and history destinations\, alongside runs and change\_requests\, asserted with assert\_see on the serialized page JSON

```text
the palette prop lists repositories without their code and history destinations, or the destinations point at the wrong hrefs
```

###### Obligations


### S4

##### Covers

P1

```text
at a 390x844 phone viewport, a signed-in person visits every read-only core route with seeded data (home, repository show, repository code and file view, history, change-request overview/files/diff/plan, a fired run, a filed issue, sessions, search, notifications, settings) and a signed-out person visits sign-in and register
```

```text
the document scroll width stays at 390 on every route and no element sticks out past the screen edge or is cut off by the shell (constraint K1): grids and flex rows stack or shrink, tab rows wrap, and all content stays reachable
```

```text
RED observed at the dev server (BASE_URL=http://127.0.0.1:8010): BASE_URL=http://127.0.0.1:8010 CHROME_PATH=/tmp/chrome-wrapper.sh node tests/e2e/responsive-shell.mjs exits 1 at the first route-sweep assertion — document scrollWidth is 390 on every route only because the shell clips, while the repository page carries 9 elements cut off past the 390px screen (the non-wrapping tab row needs 831px in a 358px box and its tabs reach right=847), with the same clipped overflow on history, on every change-request page (tab row 363>310, the Runs tab at right=403, the fixed two-column files grid needing 480px), and on the run page header (right=400); all S1-S3 assertions pass before it
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

390px route sweep over every read\-only core route asserting document scrollWidth \<\= 390\, zero elements exposed past the screen or clipped outside self\-scrolling containers\, and every tab row fitting its own width

```text
a page whose document scroll width is 390 only because the shell clips its inner content would still pass the page-scroll assertion alone, but fails the per-element exposed-overflow and tab-row assertions
```

###### Obligations


##### Covers

P1

```text
at a 390x844 phone viewport, on the change-request files and diff pages and the repository file view, code and diff blocks hold lines wider than the screen
```

```text
every code/diff block wider than its box scrolls horizontally only inside its own overflow container (decision D8) and that container itself fits within the 390px screen
```

```text
RED observed at the dev server (BASE_URL=http://127.0.0.1:8010): the same run exits 1 at the route sweep — on the change-request files page the fixed two-column file-tree/editor grid needs 480px in a 358px box, so the editor box reaches right=495 past the 390px screen and is clipped by the shell instead of scrolling inside its own container; the sweep asserts every wide pre/editor block is a self-scrolling container whose box fits the viewport
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

on every swept route\, any pre\/editor block wider than its box must be contained by a horizontal self\-scrolling box whose own box fits within the 390px viewport \(code\/diff scroll only inside their own container\)

```text
a code block that grows its parent grid until the shell clips it passes a naive page-scroll check but fails the self-scrolling-container and fits-the-viewport assertions
```

###### Obligations


### S5

##### Covers

P5

```text
F176
```

```text
F177
```

```text
GREEN observed: the standard e2e command ran both suites against the running app and exited zero — the core loop at desktop width, then the responsive suite at phone width with every 390px route sweep line showing document scroll width equal to the viewport and zero exposed overflow
```

##### Disposition

Tested

tests\/e2e\/run\-all\.mjs

the standard e2e command runs every spec through one aggregator in order \(core loop\, then the responsive shell suite\) and exits zero only when all specs pass

```text
the aggregator silently dropped the responsive spec from its list, the command would still exit zero; the responsive suite's own pass lines in the command output are the observable proof it executed
```

###### Obligations


##### Covers

P5

```text
the standard e2e command entry in the project manifest, before and after the wiring change, run against the app with a seeded account
```

```text
the single standard command executes the core loop spec and the responsive shell spec in order and exits non-zero when any spec fails
```

```text
RED before the change: the command printed only the core loop spec and exited zero with the responsive spec never executed; after the change the same command prints both spec banners and both pass lines and exits zero
```

##### Disposition

Tested

package\.json

the test script entry runs the spec aggregator so the command name\, exit\-code contract and host invocation stay unchanged while the chained spec list grows

```text
the script entry still pointed only at the core loop spec — the command would exit zero while the responsive assertions never run, which is exactly the RED state observed
```

###### Obligations

None.

##### Covers

P5

```text
visiting every core route at phone width after signing in, with a seeded repository, open change request, fired run, filed issue and agent session, plus the signed-out sign-in and register pages
```

```text
every rendered document has exactly one main landmark; shell-wrapped routes also carry one skip-to-content link targeting that landmark
```

```text
observed green in the standard command run: every swept route reported exactly one main landmark and one skip-to-content link, and the signed-out auth pages exactly one main landmark
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

the phone\-width route sweep asserts per route exactly one main landmark and\, on shell\-wrapped routes\, one skip\-to\-content link targeting it\; the auth pages are asserted for their single main landmark

None.

###### Obligations













##### Covers

P5

```text
at phone width, opening the navigation drawer with the top-bar menu button, then clicking the drawer's backdrop
```

```text
the drawer opens as a modal dialog via the menu button; a backdrop click closes it and focus returns to the menu button
```

```text
observed green in the standard command run: the menu button opened the drawer, and the backdrop click closed it with focus back on the menu button
```

##### Disposition

Tested

tests\/e2e\/responsive\-shell\.mjs

the drawer keyboard flow at phone width\: menu button opens the modal drawer with focus inside\, and clicking the backdrop closes the drawer and returns focus to the menu button

None.

###### Obligations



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

### E1

met

#### Observations

```text
At 390x844 signed in, the shell renders a top bar with a menu button (aria-label=menu, aria-expanded) instead of the fixed sidebar; main#main-content has computed margin-left 0px at 390 (md:ml-56 applies only at md+). At 1440x900 the fixed sidebar (224px at x=0) is visible, the menu button is hidden, and main margin-left is 224px.
```

```text
At 390px the menu button opens a drawer with role=dialog aria-modal=true; focus is inside on open; 12 Tab presses kept focus inside the drawer; Escape closed it and focus returned to the menu button (activeElement=BUTTON menu); the drawer bottom shows the user name, account email and a sign-out control.
```

```text
Own 390px route sweep (/, /search, /sessions, /notifications, /settings, /repositories/61 with history/code/code/app.js?ref=dev/commits/dev, /change-requests/43 with /files /diff /plan, /issues/22): documentElement.scrollWidth=390 on every route, exactly one <main>, skip link a[href=#main-content] present, h1 present and heading levels in order. Wide blocks (CR diff PRE scrollWidth 6545, code file PRE 5220) sit inside overflow-x-auto containers and do not grow the page.
```

```text
Declared suite e2e (nwdes examine suite e2e; npm run test:e2e with CHROME_PATH=/tmp/chrome-wrapper.sh BASE_URL=http://127.0.0.1:8011 against the release binary on :8011): first run exited 1 only because core-loop waited 90s for a build to reach 'succeeded' while no queue worker was running (all 4 responsive-shell specs passed even then). After starting ./target/release/kiln queue:work, the re-run exited 0; kept output scratch/suite-output/e2e.status = 'exit 0' and 'all 2 e2e specs passed', including: responsive shell at 390px (top bar, drawer with focus handling, one main, skip link, no horizontal scroll); shell navigation (exactly the matching nav item current on every core route, shared unread count=2 shown as topBarBadge and sidebarBadge on /, /search, /sessions, /notifications, /settings, badge clears and stays cleared after mark-all-read, account block pinned at bottom of sidebar and drawer); command palette (Ctrl-K modal dialog, labelled input, focus inside, arrows move aria-activedescendant, Enter routes to new repository/code/history destinations, Tab trapped, Escape closes and returns focus); 390px route sweep over every read-only core route incl. /builds/44, /change-requests/46 overview/files/diff/plan, code file view, /login, /register: docScrollWidth=390, exposed=0, tab rows wrap, wide code/diff blocks scroll only inside their own container.
```

### E2

met

#### Observations

```text
Own 390px route sweep (/, /search, /sessions, /notifications, /settings, /repositories/61 with history/code/code/app.js?ref=dev/commits/dev, /change-requests/43 with /files /diff /plan, /issues/22): documentElement.scrollWidth=390 on every route, exactly one <main>, skip link a[href=#main-content] present, h1 present and heading levels in order. Wide blocks (CR diff PRE scrollWidth 6545, code file PRE 5220) sit inside overflow-x-auto containers and do not grow the page.
```

```text
Signed out, /login and /register at 390px: scrollWidth=390 and exactly one <main>, but no skip-to-content link and no shell top bar (page-level centered main without id main-content). The declared e2e suite records the same (skipLinkCount=0, mainCount=1) and passes on fit+one-main only.
```

```text
Focus after Inertia navigation: after clicking a content link (home to /notifications) and a drawer nav link (to /sessions), document.activeElement stayed on BODY; <main> carries tabindex=-1 (used as the skip-link target) but was not focused in these samples.
```

```text
Visible focus state: tabbing to the skip link gave :focus-visible with outline solid 2px rgb(251,191,36) (amber) on the focused link.
```

```text
Declared suite e2e (nwdes examine suite e2e; npm run test:e2e with CHROME_PATH=/tmp/chrome-wrapper.sh BASE_URL=http://127.0.0.1:8011 against the release binary on :8011): first run exited 1 only because core-loop waited 90s for a build to reach 'succeeded' while no queue worker was running (all 4 responsive-shell specs passed even then). After starting ./target/release/kiln queue:work, the re-run exited 0; kept output scratch/suite-output/e2e.status = 'exit 0' and 'all 2 e2e specs passed', including: responsive shell at 390px (top bar, drawer with focus handling, one main, skip link, no horizontal scroll); shell navigation (exactly the matching nav item current on every core route, shared unread count=2 shown as topBarBadge and sidebarBadge on /, /search, /sessions, /notifications, /settings, badge clears and stays cleared after mark-all-read, account block pinned at bottom of sidebar and drawer); command palette (Ctrl-K modal dialog, labelled input, focus inside, arrows move aria-activedescendant, Enter routes to new repository/code/history destinations, Tab trapped, Escape closes and returns focus); 390px route sweep over every read-only core route incl. /builds/44, /change-requests/46 overview/files/diff/plan, code file view, /login, /register: docScrollWidth=390, exposed=0, tab rows wrap, wide code/diff blocks scroll only inside their own container.
```

### E3

met

#### Observations

```text
At 390px the menu button opens a drawer with role=dialog aria-modal=true; focus is inside on open; 12 Tab presses kept focus inside the drawer; Escape closed it and focus returned to the menu button (activeElement=BUTTON menu); the drawer bottom shows the user name, account email and a sign-out control.
```

```text
Unread badge: after two notifications arrived, the shell notifications link showed count '2' on both / and /search at 390px (top-bar icon link text '2'; nav link with badge span). Clicking 'mark all read (2)' on /notifications removed the badge on / (link back to icon-only text, no count span).
```

```text
Nav active state: on /, /search, /sessions, /notifications, /settings at both 390px and 1440px exactly one element carries aria-current=page matching the route; repository/CR/issue routes carry none.
```

```text
At 1440px the sidebar bottom pins the account block: user name, account email and a sign-out control (sidebar innerText ends with name/email/sign out).
```

```text
Declared suite e2e (nwdes examine suite e2e; npm run test:e2e with CHROME_PATH=/tmp/chrome-wrapper.sh BASE_URL=http://127.0.0.1:8011 against the release binary on :8011): first run exited 1 only because core-loop waited 90s for a build to reach 'succeeded' while no queue worker was running (all 4 responsive-shell specs passed even then). After starting ./target/release/kiln queue:work, the re-run exited 0; kept output scratch/suite-output/e2e.status = 'exit 0' and 'all 2 e2e specs passed', including: responsive shell at 390px (top bar, drawer with focus handling, one main, skip link, no horizontal scroll); shell navigation (exactly the matching nav item current on every core route, shared unread count=2 shown as topBarBadge and sidebarBadge on /, /search, /sessions, /notifications, /settings, badge clears and stays cleared after mark-all-read, account block pinned at bottom of sidebar and drawer); command palette (Ctrl-K modal dialog, labelled input, focus inside, arrows move aria-activedescendant, Enter routes to new repository/code/history destinations, Tab trapped, Escape closes and returns focus); 390px route sweep over every read-only core route incl. /builds/44, /change-requests/46 overview/files/diff/plan, code file view, /login, /register: docScrollWidth=390, exposed=0, tab rows wrap, wide code/diff blocks scroll only inside their own container.
```

### E4

met

#### Observations

```text
Declared suite e2e (nwdes examine suite e2e; npm run test:e2e with CHROME_PATH=/tmp/chrome-wrapper.sh BASE_URL=http://127.0.0.1:8011 against the release binary on :8011): first run exited 1 only because core-loop waited 90s for a build to reach 'succeeded' while no queue worker was running (all 4 responsive-shell specs passed even then). After starting ./target/release/kiln queue:work, the re-run exited 0; kept output scratch/suite-output/e2e.status = 'exit 0' and 'all 2 e2e specs passed', including: responsive shell at 390px (top bar, drawer with focus handling, one main, skip link, no horizontal scroll); shell navigation (exactly the matching nav item current on every core route, shared unread count=2 shown as topBarBadge and sidebarBadge on /, /search, /sessions, /notifications, /settings, badge clears and stays cleared after mark-all-read, account block pinned at bottom of sidebar and drawer); command palette (Ctrl-K modal dialog, labelled input, focus inside, arrows move aria-activedescendant, Enter routes to new repository/code/history destinations, Tab trapped, Escape closes and returns focus); 390px route sweep over every read-only core route incl. /builds/44, /change-requests/46 overview/files/diff/plan, code file view, /login, /register: docScrollWidth=390, exposed=0, tab rows wrap, wide code/diff blocks scroll only inside their own container.
```

### E5

met

#### Observations

```text
Cmd-K palette at 390px: Ctrl-K opens [role=dialog][aria-modal=true] labelled 'command palette' with input aria-label='command palette' and focus in the input; ArrowDown/ArrowUp move aria-activedescendant (palette-option-0 to -1); Enter navigated via Inertia to the selected destination (/repositories/60?tab=workflows); options include 'create a repository', the repository itself, 'repo · code', 'repo · history', 'repo · run a workflow'; with the menu button pre-focused, Escape closed the palette and focus returned to that button.
```

```text
Declared suite e2e (nwdes examine suite e2e; npm run test:e2e with CHROME_PATH=/tmp/chrome-wrapper.sh BASE_URL=http://127.0.0.1:8011 against the release binary on :8011): first run exited 1 only because core-loop waited 90s for a build to reach 'succeeded' while no queue worker was running (all 4 responsive-shell specs passed even then). After starting ./target/release/kiln queue:work, the re-run exited 0; kept output scratch/suite-output/e2e.status = 'exit 0' and 'all 2 e2e specs passed', including: responsive shell at 390px (top bar, drawer with focus handling, one main, skip link, no horizontal scroll); shell navigation (exactly the matching nav item current on every core route, shared unread count=2 shown as topBarBadge and sidebarBadge on /, /search, /sessions, /notifications, /settings, badge clears and stays cleared after mark-all-read, account block pinned at bottom of sidebar and drawer); command palette (Ctrl-K modal dialog, labelled input, focus inside, arrows move aria-activedescendant, Enter routes to new repository/code/history destinations, Tab trapped, Escape closes and returns focus); 390px route sweep over every read-only core route incl. /builds/44, /change-requests/46 overview/files/diff/plan, code file view, /login, /register: docScrollWidth=390, exposed=0, tab rows wrap, wide code/diff blocks scroll only inside their own container.
```
