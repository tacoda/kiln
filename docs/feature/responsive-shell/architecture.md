# Architecture brief: responsive\-shell

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Shell breakpoint is Tailwind md (768px): below md the fixed w-56 sidebar and ml-56 main margin are replaced by a top bar with a menu button opening a drawer; at md and up the current sidebar layout is kept (sidebar md:fixed md:w-56, main md:ml-56)
```
Governed slices: S1

#### D2

```text
AppLayout owns the single <main> landmark of every shell-wrapped document (id main-content, tabIndex -1); app.tsx keeps excluding Auth/* and Error from the wrapper, so Login/Register/Error keep exactly one own <main>; no page component renders <main>
```
Governed slices: S1

#### D3

```text
Skip-to-content link is the first focusable element of the shell and targets #main-content; after each Inertia navigation app.tsx (router on finish) moves focus to #main-content unless focus is already inside it (e.g. an open palette)
```
Governed slices: S1

#### D4

```text
One owner for overlay focus rules: resources/js/lib/focus.ts exports useFocusTrap (Tab/Shift-Tab cycle inside the overlay, Escape closes, focus returns to the element focused before open); the mobile drawer and the command palette both consume it
```
Governed slices: S1, S3

#### D5

```text
Active nav is derived, not stored: constructor activeSection(currentUrl, href) matches on path segments (href / only active on /) and renders aria-current=page; nav items come from one NAV_ITEMS list in the layout shared by sidebar and drawer
```
Governed slices: S2

#### D6

```text
Unread notifications count is a shared Inertia prop notifications.unread_count produced once in HandleInertiaRequests::share (COUNT Notification WHERE user_id = user AND read_at IS NULL); the shell badge reads it and refreshes on any Inertia visit/redirect after read-all or an individual read
```
Governed slices: S2

#### D7

```text
Palette destinations are produced server-side in palette() (handle_inertia_requests.rs) and extended per repository with code (/repositories/{id}/code) and history (/repositories/{id}/history) next to the existing new-repository entry; the palette filters and navigates client-side with arrows/Enter/Escape and aria-activedescendant
```
Governed slices: S3

#### D8

```text
390px overflow policy: flex/grid children get min-w-0, rows use flex-wrap, fixed widths above 390px are removed, long tokens (SHAs, URLs, repo names) wrap (break-all) or truncate, and code/diff/CodeMirror blocks scroll only inside their own overflow-x-auto container
```
Governed slices: S4

#### D9

```text
E2E split: new tests/e2e/responsive-shell.mjs runs the 390px/keyboard assertions and npm run test:e2e chains core-loop.mjs then responsive-shell.mjs; browser launch + register helper shared via tests/e2e/lib.mjs; core-loop.mjs keeps its 1440px viewport
```
Governed slices: S5

#### D10

```text
Formal verification: no Quint/TLA+/Agda model for any claim. No model for the drawer/palette focus protocol: single actor, no shared mutable state across actors, and every transition (open, Tab cycle, Escape, choose) is executed by keyboard steps against the real DOM in tests/e2e/responsive-shell.mjs. No model for the unread badge: single writer (mark_read via /notifications/read-all) with the count re-derived per request in share(), checked by tests/notifications.rs. No model for the single-main invariant: no state, a static DOM property checked per route. Liveness non-applicable (recorded in the Liveness closure); claim-to-checker map: all claims -> Playwright e2e + cargo feature tests, none -> model checker
```

### Constraints

#### K1

```text
At a 390px viewport every read-only core route (/, /repositories/{id}, change-request overview/files-view/diff/impact, /builds/{id}, /issues/{id}, /sessions, /agent-runs/{id}, /search, /notifications, /settings, /login, /register) has document.documentElement.scrollWidth <= 390; code/diff/CodeMirror containers may scroll inside their own overflow-x-auto box only
```
Governed slices: S1, S4

#### K2

```text
Every document has exactly one main landmark and a skip-to-content link targeting it; pages keep one h1 and logical heading order; focus states stay visible via the existing global :focus-visible ring in resources/css/app.css
```
Governed slices: S1

#### K3

```text
Drawer and command palette are fully keyboard operable: role=dialog, aria-modal=true, labelled input, focus trapped while open, Escape closes, focus returns to the opener; selection follows arrows, not mouse hover
```
Governed slices: S1, S3

#### K4

```text
Mobile is read-only: editing flows may show a clear note at 390px; no editing capability is promised on phones (out of scope per issue #5)
```
Governed slices: S4

#### K5

```text
Viewport meta width=device-width initial-scale=1 stays in resources/views/app.html; the shell breakpoint is the stock Tailwind md (768px); colors only from the @theme tokens in resources/css/app.css
```
Governed slices: S1, S4

### Reuse

None.

### Impact

None.

### Agreement

None.

### Not applicable

None.

### Boundaries

```text
Inertia page render through AppLayout (resources/js/app.tsx resolve) with shared props produced by HandleInertiaRequests::share (src/http/middleware/handle_inertia_requests.rs)
```

#### Driven ports

```text
page components under resources/js/pages/**, shell components (command_palette.tsx, focus overlay) under resources/js/components/**
```

```text
pages and components consume the shell and shared props; the shell consumes only usePage props; the Rust middleware owns prop production; the frontend calls the backend only through declared routes in src/routes/web.rs
```

#### Failures

##### B1

```text
any core route at viewport 390px has document.documentElement.scrollWidth > 390, or an overlay/keyboard assertion fails
```

Refusal

```text
responsive-shell.mjs fails the step, writes tests/e2e/failure.png with the page URL, and npm run test:e2e exits non-zero
```

### Observations

```text
At viewport 390px, document.documentElement.scrollWidth vs 390 on each core route (Playwright page.evaluate)
```

number \(px\)

```text
inner-container overflow (allowed for code/diff) from page overflow; the assertion is page-level scrollWidth only, container scroll is asserted separately as overflow-x-auto on the block
```

```text
document.querySelectorAll("main").length per rendered route plus presence of a skip link whose href targets the main id
```

integer \+ boolean

```text
landmark semantics from raw tag count if a page adds role=main; the law asserts both tag count = 1 and no role=main duplicates
```

```text
Shell badge text and aria-current=page attributes in the rendered nav at a given URL
```

string badge \/ set of hrefs

```text
why a count changed (which notifications were read); it observes only the current shared-prop-derived value
```

```text
Focus position during overlay interaction: document.activeElement before open, inside trap after Tab cycles, and after Escape/close
```

element id\/selector

```text
visual focus ring pixels; it observes focusability order, the visible ring is covered by the global :focus-visible CSS
```

### Equality

rendered\-document landmark and nav observations \(main count\, skip target\, aria\-current set\)

```text
two shell renderings are equal iff both have exactly one main, the same skip-link target, and the same active nav href for the current URL; representation (sidebar vs drawer) is not part of equality
```

### Constructors

activeSection

activeSection\(currentUrl\: string\, href\: string\)\: boolean — true iff path segments match with href \/ requiring exact \/

unreadBadge

unreadBadge\(count\: number\)\: \{ show\: boolean\; label\: string \} — renders nothing at count 0\, numeric badge \(99\+ cap\) above 0\; count comes only from the shared prop notifications\.unread\_count

### Laws

#### L1

```text
Every rendered document (shell-wrapped routes plus Auth/* and Error) has exactly one main landmark and one skip-to-content link targeting it
```

Invariant

Adapter

resources\/js\/layouts\/app\_layout\.tsx

##### Treatment

Finite

###### Cases

```text
/
```

```text
/search
```

```text
/sessions
```

```text
/notifications
```

```text
/settings
```

```text
/login
```

```text
/register
```

```text
/repositories/1
```

```text
/change-requests/1
```

```text
/builds/1
```

```text
/agent-runs/1
```

```text
/issues/1
```

```text
the route set is closed (core routes in src/routes/web.rs), so exhaustive per-route e2e assertions cover the domain; no generator needed
```

##### Evidence

None.

#### L2

```text
While a shell overlay (drawer or palette) is open, Tab/Shift-Tab cycle focus inside it, Escape closes it, and closing returns focus to the element focused before open
```

Invariant

Adapter

resources\/js\/lib\/focus\.ts

##### Treatment

Finite

###### Cases

```text
drawer open via menu button at 390px
```

```text
palette open via Cmd-K
```

```text
Escape from palette input
```

```text
overlay click on backdrop
```

```text
the overlay interaction set is closed (drawer, palette x open/escape/backdrop/choose), each asserted by keyboard in e2e
```

##### Evidence

None.

#### L3

```text
The unread badge equals the shared prop notifications.unread_count after every Inertia navigation (including the redirect after /notifications/read-all)
```

Invariant

Application

src\/http\/middleware\/handle\_inertia\_requests\.rs

##### Treatment

Finite

###### Cases

```text
before read-all
```

```text
after read-all redirect
```

```text
after individual read
```

```text
the mutation entry points are closed (read-all today, individual read when it lands); each path ends in an Inertia visit that re-shares props
```

##### Evidence

None.

### Refuted

```text
A fixed w-56 sidebar plus ml-56 main renders without horizontal overflow at a 390px viewport
```

```text
224px fixed sidebar overlays content and the 224px left margin leaves ~166px for content whose min widths (tables, code blocks, flex rows) exceed it, so scrollWidth > 390
```

```text
any shell-wrapped route at viewport 390px before this feature, e.g. / with the fixed sidebar (app_layout.tsx:79 ml-56)
```

### Claims

#### C1

```text
at most one nav item is active per URL (activeSection segment-boundary match)
```

```text
naive startsWith(/) marks every item active, so the shell lies about where you are (P2 broken)
```

resources\/js\/layouts\/app\_layout\.tsx

```text
usePage().url string from Inertia plus NAV_ITEMS hrefs
```

activeSection

nav rendering in sidebar and drawer \(aria\-current\=page\)

```text
set of aria-current hrefs equals {activeSection(url, href) for one href} observed via DOM
```

```text
a page rendering its own nav link with hardcoded aria-current; runtime check is the e2e aria-current assertion
```

#### C2

```text
the unread badge can only show values the backend counted (no client-side decrement that desyncs from read_at)
```

```text
a client-computed count drifts from the database after read-all on another tab/device; shell would promise stale state (P2 broken)
```

src\/http\/middleware\/handle\_inertia\_requests\.rs

```text
Notification rows with read_at NULL for the session user
```

COUNT query in share\(\) producing notifications\.unread\_count

unreadBadge in app\_layout\.tsx

```text
badge text equals shared prop after each navigation (e2e)
```

```text
deserialization of props as any in a page that recomputes; typed SharedProps in resources/js/types makes the prop path explicit, tsc checks the type (gradual typing: construction centralised, predicate not proved)
```

#### C3

```text
exactly one main landmark per document
```

```text
duplicate mains break screen-reader landmark navigation and the skip link target (P3 broken)
```

resources\/js\/app\.tsx

```text
page component module from import.meta.glob plus the Auth/Error exclusion list
```

AppLayout wrapper in resolve\(\) \(single main in app\_layout\.tsx\:79\)

every page under resources\/js\/pages except Auth and Error

```text
querySelectorAll(main).length === 1 per route (e2e)
```

```text
a new page adding its own main element; the architectural e2e law over all core routes catches it at runtime (no compile-time DOM check exists in this repo)
```

### States

Admitted

```text
overlay: closed | open, at most one of drawer/palette open at a time (opening one closes the other)
```

resources\/js\/layouts\/app\_layout\.tsx

Admitted

```text
shell breakpoint view: below-md top bar + drawer | md-and-up fixed sidebar; chosen purely from viewport width
```

resources\/js\/layouts\/app\_layout\.tsx

Excluded

```text
two main landmarks in one document; two simultaneously open overlays; horizontal page scroll at 390px
```

resources\/js\/app\.tsx

Unknown

```text
focus-return target when the opener element was unmounted by the navigation that closed the overlay; fallback is #main-content, verified by e2e
```

resources\/js\/lib\/focus\.ts

### Models

None.

### Closure

```text
single main landmark + skip link per document
```

Safety

Pass

DesignedNotBuilt

```text
the AppLayout wrapper in app.tsx resolve() is the only main producer for shell pages; Auth/Error exclusion keeps their own single main; e2e law asserts main count = 1 on all core routes (not yet run: design phase)
```

##### Evidence

None.

```text
shell shell-view states (top bar vs sidebar) and overlay open/closed
```

Inhabitation

Pass

DesignedNotBuilt

```text
both breakpoint views and both overlay states are reachable by construction (viewport resize; menu button / Cmd-K); e2e exercises each at least once
```

##### Evidence

None.

```text
every promise P1-P5 is reachable from the driving port (Inertia render through AppLayout + declared routes)
```

PublicReachability

Pass

DesignedNotBuilt

```text
each slice drives real routes in tests/e2e/responsive-shell.mjs; no behavior is internal-only
```

##### Evidence

None.

```text
overlay and navigation transitions
```

Liveness

Pass

DesignedNotBuilt

```text
no liveness claim: single-actor UI state machine, close actions (Escape/backdrop/button) are always enabled; no fairness-dependent property, so no temporal model is required
```

##### Evidence

None.

### Risks

#### Y1

Stressor

```text
long unbroken tokens (40-char SHAs, URLs, repo slugs) and wide tables/pre blocks inside core pages at 390px
```

```text
no horizontal page scroll at 390px on core routes (P1)
```

```text
inner horizontal scroll inside code/diff/CodeMirror containers; wrapped or truncated tokens
```

```text
page-level scrollWidth > 390 caused by page content
```

```text
third-party CodeMirror content width is not fully controllable; contained by overflow-x-auto on its wrapper
```

S4

#### Y2

SinglePointOfFailure

```text
resources/js/lib/focus.ts is the single owner of trap/Escape/focus-return; a defect there breaks drawer and palette together
```

```text
keyboard operability of both overlays (P1/P4)
```

```text
per-overlay styling and content
```

```text
duplicated trap logic in a second component (drift)
```

```text
focus return after the opener is unmounted falls back to #main-content (recorded Unknown state)
```

S1

#### Y3

Bypass

```text
a future page adding its own main element or hardcoded aria-current bypasses the shell-owned claims; TS cannot check DOM output
```

```text
single-main and single-active-nav laws
```

```text
Auth/* and Error pages keeping their own single main (they are unwrapped by design)
```

```text
main or role=main inside resources/js/pages
```

```text
caught only at runtime by the e2e architectural law over core routes, not at compile time
```

S5

#### Y4

Stressor

```text
HandleInertiaRequests::share now runs one extra COUNT query per request for unread_count
```

```text
badge correctness (P2)
```

```text
indexed count on notifications(user_id, read_at) keeps it cheap
```

```text
per-row loading of notifications in share() to compute the count client-side
```

```text
count query runs even on asset/partial requests that do not render the badge; accepted cost, one indexed COUNT
```

S2

### Architectural tests

None.

### Contract tests

None.

## Slices

### S1

#### Targets

resources\/js\/layouts\/app\_layout\.tsx

Extend

```text
sidebar/main become responsive (md: breakpoint), top bar + drawer mount, skip link, single main with id/tabIndex
```

resources\/js\/lib\/focus\.ts

Create

```text
single owner of useFocusTrap: Tab cycle, Escape close, focus return to opener
```

resources\/js\/components\/mobile\_drawer\.tsx

Create

```text
below-md navigation drawer consuming useFocusTrap; hosts nav, unread badge slot, user block
```

resources\/js\/app\.tsx

Extend

```text
router on finish moves focus to #main-content after navigation unless focus is already inside it
```

tests\/e2e\/responsive\-shell\.mjs

#### Verification

```text
npm run test:e2e
npm run types:check
```

#### Supports

tests\/e2e\/lib\.mjs

None.

None.

#### Public oracle

```text
viewport 390x844; sign in; open /; click the menu button; Tab through the drawer; press Escape
```

```text
top bar visible instead of sidebar; drawer open with role=dialog, focus trapped inside; exactly one main; skip link present; Escape closes the drawer and focus returns to the menu button; scrollWidth <= 390
```

```text
scrollWidth > 390, main count != 1, focus escapes the drawer, or focus not returned after Escape
```

##### Promises

P1

P3

#### Prefactoring

```text
L1/L3: extract overlay focus rules (trap, Escape, focus return) into the new single owner resources/js/lib/focus.ts before wiring any overlay; follow-up change: command_palette.tsx adopts useFocusTrap in S3
```

```text
existing palette keyboard behavior (Cmd-K toggle, arrows, Enter, Escape) and core-loop.mjs flows stay green
```

tests\/e2e\/core\-loop\.mjs

##### Verification

```text
npm run test:e2e
npm run types:check
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

useFocusTrap

resources\/js\/lib\/focus\.ts

CreateNew

```text
no focus-trap code exists today (palette has none); the hook is created once here and reused by the palette in S3
```

MobileDrawer

resources\/js\/components\/mobile\_drawer\.tsx

CreateNew

```text
new drawer component; no existing drawer in the repo
```

AppLayout

resources\/js\/layouts\/app\_layout\.tsx\:12

Extend

```text
shell extended in place: md breakpoint, top bar + drawer, skip link, single main with id/tabIndex
```

createInertiaApp

resources\/js\/app\.tsx\:12

Extend

```text
persistent-layout resolve wrap reused; only a router on(finish) focus-to-main handler is added
```

Button

resources\/js\/components\/button\.tsx\:19

Reuse

```text
consulted owner: menu button and sign-out reuse the one Button component
```

##### Impact

layout

resources\/js\/layouts\/app\_layout\.tsx\:14\-79

Changed

```text
fixed w-56 aside and ml-56 main become md:-prefixed; below md a top bar with menu button renders instead and main has no left margin; skip link added; drawer mounted
```

wiring

resources\/js\/app\.tsx\:33

Changed

```text
resolve() wrap kept identical; a router on(finish) listener is added to move focus to #main-content after navigation
```

new\-module

resources\/js\/lib\/focus\.ts

Changed

```text
new file; no existing module imports it yet (palette adoption is S3)
```

new\-component

resources\/js\/components\/mobile\_drawer\.tsx

Changed

```text
new file; consumed only by app_layout.tsx
```

##### Agreement

persistent layout wrap\: app\.tsx resolve returns AppLayout\-wrapped page for every name not starting with Auth\/ and not Error

resources\/js\/app\.tsx\:30\-42

Producer

UnchangedCompatible

```text
producer (app.tsx) and consumers (all pages) ship in the same commit; the wrap contract is unchanged in S1
```

shared Inertia props auth used by AppLayout

src\/http\/middleware\/handle\_inertia\_requests\.rs\:19\-27

Consumer

UnchangedCompatible

```text
app_layout.tsx keeps reading auth.user; S1 adds no prop (unread_count arrives in S2)
```

##### Not applicable

contract_tests

```text
S1 changes no persisted or wire contract: the layout wrap and shared-prop shape are same-deployable, same-commit React/Rust pairs covered by the architectural e2e law; no party can change apart (no persisted data, single deployable)
```

##### Boundaries

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

###### T7

```text
every core route renders exactly one main landmark, a skip-to-content link targeting it, and at 390px shows the top bar with a working drawer (trap/Escape/focus return); no horizontal page scroll from the shell itself
```

tests\/e2e\/responsive\-shell\.mjs

```text
npm run test:e2e
```

##### Contract tests

None.

### S2

#### Targets

src\/http\/middleware\/handle\_inertia\_requests\.rs

Extend

```text
share() adds notifications.unread_count via one COUNT query on Notification where read_at is null
```

resources\/js\/layouts\/app\_layout\.tsx

Extend

```text
nav items derive aria-current from usePage().url via activeSection; unread badge rendered on the notifications link in sidebar, top bar and drawer; user name/email/sign-out pinned to the bottom of both
```

resources\/js\/types\/index\.d\.ts

Create

```text
one SharedProps type (auth, palette, notifications.unread_count) so the layout, palette and pages stop re-declaring usePage generics
```

tests\/e2e\/responsive\-shell\.mjs

#### Verification

```text
npm run test:e2e
cargo test notifications
```

#### Supports

tests\/notifications\.rs

None.

None.

#### Public oracle

```text
sign in, trigger a notification, load / and /search, then POST /notifications/read-all and land on /notifications
```

```text
badge shows the unread count on every shell route; exactly one nav item has aria-current=page matching the URL; after read-all the badge is gone; user name/email/sign-out at the bottom of sidebar and drawer
```

```text
badge value differs from the DB unread count, zero or multiple aria-current items, or badge still present after read-all
```

##### Promises

P2

#### Prefactoring

```text
L1: hoist the repeated usePage generics (auth, palette) into resources/js/types/index.d.ts SharedProps; follow-up change: command_palette.tsx and pages adopt SharedProps instead of local prop types in S3 and later slices
```

```text
prop shapes consumed today are byte-identical; tsc proves the switch compiles
```

tests\/notifications\.rs

##### Verification

```text
cargo test notifications
npm run types:check
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

auth

src\/http\/middleware\/handle\_inertia\_requests\.rs\:22

Extend

```text
share() extended with notifications.unread_count COUNT beside the existing auth prop
```

nav

resources\/js\/layouts\/app\_layout\.tsx\:23

Extend

```text
nav becomes one NAV_ITEMS list rendered in sidebar/top bar/drawer with aria-current and unread badge
```

SharedProps

resources\/js\/types\/index\.d\.ts

CreateNew

```text
new shared types file; no existing types module to extend
```

read\_at

src\/models\/notification\.rs\:13

Reuse

```text
consulted owner: unread count reads the existing Notification.read_at column, no schema change
```

##### Impact

shared\-props

src\/http\/middleware\/handle\_inertia\_requests\.rs\:15\-30

Changed

```text
share() gains the unread COUNT; additive prop, every page receives it but only the shell reads it
```

shell\-render

resources\/js\/layouts\/app\_layout\.tsx\:25\-77

Changed

```text
nav links get aria-current and the badge; user block duplicated into drawer bottom; no page file changes
```

types

resources\/js\/types\/index\.d\.ts

Changed

```text
new shared types file; app_layout and command_palette switch to it (palette switch lands with S3)
```

##### Agreement

shared Inertia props JSON\: share\(\) produces name\/auth\/features\/palette plus new notifications\.unread\_count

src\/http\/middleware\/handle\_inertia\_requests\.rs\:19\-27

Producer

Migrated

```text
additive prop notifications.unread_count; existing consumers keep working, app_layout reads the new key; Rust feature tests assert the shape
```

unread badge refresh\: POST \/notifications\/read\-all marks rows read then redirects to the notifications index\, so the next Inertia response re\-shares unread\_count \= 0

src\/http\/handlers\/notifications\.rs\:20\-34

Consumer

Migrated

```text
producer is the read-all handler + share(); consumer is the shell badge; individual-read route does not exist yet, the badge contract is defined so any future individual-read redirect satisfies it the same way
```

##### Not applicable

None.

##### Boundaries

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

###### T1

```text
aria-current=page on exactly the matching nav item per core route; unread badge equals notifications.unread_count and drops to hidden after read-all; user name/email/sign-out visible at the bottom of sidebar and drawer
```

tests\/e2e\/responsive\-shell\.mjs

```text
npm run test:e2e
```

##### Contract tests

###### T2

```text
every Inertia response for an authenticated user shares notifications.unread_count equal to the count of unread Notification rows
```

shared props JSON key notifications\.unread\_count\: number

src\/http\/middleware\/handle\_inertia\_requests\.rs

resources\/js\/layouts\/app\_layout\.tsx

```text
assert the shared prop in the rendered page props equals Notification::query().filter(read_at.is_null()).count()
```

tests\/notifications\.rs

```text
cargo test notifications
```

### S3

#### Targets

resources\/js\/components\/command\_palette\.tsx

Extend

```text
add aria-modal=true and aria-labelledby to the existing role=dialog box, wire useFocusTrap (trap + Escape + focus return to the element focused before Cmd-K), aria-activedescendant listbox semantics, keep arrows/Enter fully keyboard-driven
```

src\/http\/middleware\/handle\_inertia\_requests\.rs

Extend

```text
palette() adds per-repository code (/repositories/{id}/code) and history (/repositories/{id}/history) destinations next to the existing new-repository entry
```

tests\/e2e\/responsive\-shell\.mjs

#### Verification

```text
npm run test:e2e
cargo test --test repositories palette
```

#### Supports

tests\/repositories\.rs

None.

None.

#### Public oracle

```text
press Cmd-K on /, type a repository name, ArrowDown/ArrowUp, Enter; reopen, press Escape
```

```text
dialog opens with focus in the labelled input, selection follows arrows via aria-activedescendant, Enter routes via Inertia, Escape closes and focus returns to the previously focused element; destinations include new repository, each repository code and history
```

```text
focus leaves the dialog while open, Enter navigates the wrong destination, Escape does not close, or focus is not returned
```

##### Promises

P4

#### Prefactoring

```text
L3: palette adopts useFocusTrap and SharedProps (decision from S1/S2) so dialog semantics live in one place; follow-up change: none, palette behavior is fully covered by responsive-shell.mjs keyboard flow
```

```text
Cmd-K toggle, query filtering, arrows/Enter navigation and core-loop.mjs palette step stay green
```

tests\/e2e\/core\-loop\.mjs

##### Verification

```text
npm run test:e2e
npm run types:check
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

router\.visit

resources\/js\/components\/command\_palette\.tsx\:108

Reuse

```text
Enter navigation keeps using Inertia router.visit; only focus handling changes
```

CommandPalette

resources\/js\/components\/command\_palette\.tsx\:27

Extend

```text
palette extended: adopts useFocusTrap from resources/js/lib/focus.ts (S1 owner), aria-modal, labelled input, aria-activedescendant
```

palette

src\/http\/middleware\/handle\_inertia\_requests\.rs\:36

Extend

```text
palette() extended with per-repository code and history destinations
```

##### Impact

component

resources\/js\/components\/command\_palette\.tsx\:111\-185

Changed

```text
dialog semantics + focus trap + focus return; overlay click-close kept; hover selection stays but is no longer required for operation
```

shared\-props

src\/http\/middleware\/handle\_inertia\_requests\.rs\:36\-105

Changed

```text
palette payload gains code/history entries per repository; payload size stays bounded by the existing limit(10) repositories
```

##### Agreement

palette shared prop\: repositories\/change\_requests\/runs arrays serialized by palette\(\) in share\(\)

src\/http\/middleware\/handle\_inertia\_requests\.rs\:84\-109

Producer

Migrated

```text
arrays gain per-repository code/history destinations consumed by the same client code; existing Rust palette tests in tests/repositories.rs assert the wire shape and are extended for the new entries
```

palette shared prop consumed by CommandPalette destinations useMemo

resources\/js\/components\/command\_palette\.tsx\:51\-103

Consumer

Migrated

```text
consumer maps the same three arrays plus static entries; new destinations render through the same Destination type
```

##### Not applicable

None.

##### Boundaries

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

###### T3

```text
Cmd-K/Ctrl-K opens the palette as role=dialog aria-modal=true with a labelled input, focus trapped, arrows move aria-activedescendant, Enter navigates, Escape closes and returns focus; new repository, code and history destinations present
```

tests\/e2e\/responsive\-shell\.mjs

```text
npm run test:e2e
```

##### Contract tests

###### T4

```text
the shared palette prop lists repositories with their code and history destinations (and runs/change_requests as before) for the signed-in user
```

shared props JSON key palette\.repositories with id\/name\; client derives code\/history hrefs

src\/http\/middleware\/handle\_inertia\_requests\.rs

resources\/js\/components\/command\_palette\.tsx

```text
assert_see on the serialized palette JSON in the page props (same mechanism as the existing palette tests)
```

tests\/repositories\.rs

```text
cargo test --test repositories palette
```

### S4

#### Targets

resources\/js\/components\/scroll\_x\.tsx

Create

```text
one shared overflow-x-auto wrapper for code/diff/CodeMirror blocks so inner scroll is consistent and never leaks to page scroll
```

resources\/js\/pages\/Dashboard\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Code\/Show\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/ChangeRequests\/Diff\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/ChangeRequests\/Plan\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Builds\/Show\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Issues\/Show\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/AgentRuns\/Index\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/AgentRuns\/Show\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Search\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Notifications\/Index\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Settings\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Auth\/Login\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/pages\/Auth\/Register\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/components\/diff\_view\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

resources\/js\/components\/coal\_bed\.tsx

Extend

```text
390px overflow fix: min-w-0 on flex/grid children, flex-wrap on rows, long tokens break-all/truncate, code blocks inside ScrollX
```

tests\/e2e\/responsive\-shell\.mjs

#### Verification

```text
npm run test:e2e
npm run types:check
```

#### Supports

tests\/e2e\/lib\.mjs

None.

None.

#### Public oracle

```text
viewport 390x844; visit each read-only core route with seeded data (repository with runs, open CR with diff, notifications, sessions)
```

```text
document.documentElement.scrollWidth <= 390 on every route; wide code/diff/log blocks show their own horizontal scrollbar without growing the page
```

```text
scrollWidth > 390 on any core route, or a code block growing the page instead of scrolling inside its container
```

##### Promises

P1

#### Prefactoring

```text
L2/L3: introduce ScrollX once and apply the min-w-0/flex-wrap policy page by page (largest first: Repositories/Show, Builds/Show, ChangeRequests/*); follow-up change: S5 runs the 390px no-overflow assertions over all core routes
```

```text
desktop layout at >=md and all core-loop.mjs flows stay pixel-equivalent (class-only changes, no structural DOM edits)
```

tests\/e2e\/core\-loop\.mjs

##### Verification

```text
npm run test:e2e
npm run types:check
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

ScrollX

resources\/js\/components\/scroll\_x\.tsx

CreateNew

```text
new shared wrapper; diff_view.tsx, Code/Show.tsx, Files.tsx and Builds/Show.tsx adopt it (Reuse) so code/diff/log blocks scroll only inside their own container
```

Dashboard

resources\/js\/pages\/Dashboard\.tsx\:43

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Show

resources\/js\/pages\/Repositories\/Show\.tsx\:117

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Show

resources\/js\/pages\/Code\/Show\.tsx\:40

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Show

resources\/js\/pages\/ChangeRequests\/Show\.tsx\:124

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Files

resources\/js\/pages\/ChangeRequests\/Files\.tsx\:45

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Diff

resources\/js\/pages\/ChangeRequests\/Diff\.tsx\:37

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Plan

resources\/js\/pages\/ChangeRequests\/Plan\.tsx\:48

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Show

resources\/js\/pages\/Builds\/Show\.tsx\:153

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Show

resources\/js\/pages\/Issues\/Show\.tsx\:22

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Index

resources\/js\/pages\/AgentRuns\/Index\.tsx\:30

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Show

resources\/js\/pages\/AgentRuns\/Show\.tsx\:22

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Search

resources\/js\/pages\/Search\.tsx\:27

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

NotificationsIndex

resources\/js\/pages\/Notifications\/Index\.tsx\:17

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Settings

resources\/js\/pages\/Settings\.tsx\:23

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Login

resources\/js\/pages\/Auth\/Login\.tsx\:7

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

Register

resources\/js\/pages\/Auth\/Register\.tsx\:7

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

DiffView

resources\/js\/components\/diff\_view\.tsx\:15

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

CoalBed

resources\/js\/components\/coal\_bed\.tsx\:22

Extend

```text
page component extended in place with 390px overflow classes only (min-w-0, flex-wrap, break-all, ScrollX); desktop unchanged
```

##### Impact

page\-layout

resources\/js\/pages\/Dashboard\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Repositories\/Show\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Code\/Show\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/ChangeRequests\/Diff\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/ChangeRequests\/Plan\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Builds\/Show\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Issues\/Show\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/AgentRuns\/Index\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/AgentRuns\/Show\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Search\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Notifications\/Index\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Settings\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Auth\/Login\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/pages\/Auth\/Register\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/components\/diff\_view\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

page\-layout

resources\/js\/components\/coal\_bed\.tsx

Changed

```text
class-only change: min-w-0 on flex/grid children, flex-wrap on rows, break-all/truncate on long tokens, code blocks in ScrollX; desktop (>=md) rendering unchanged
```

new\-component

resources\/js\/components\/scroll\_x\.tsx

Changed

```text
new wrapper component; consumed by diff_view and the code/files/build pages
```

##### Agreement

pages render as children inside the AppLayout main slot \(app\.tsx resolve wrap\)

resources\/js\/app\.tsx\:33\-41

Consumer

UnchangedCompatible

```text
S4 changes only classNames inside pages; the shell children slot and all route props are unchanged
```

##### Not applicable

contract_tests

```text
S4 touches no shared wire or persisted contract: class-only page changes ship with the shell in the same commit and deployable; the only cross-party surface (shell main slot) is covered by the architectural e2e law
```

##### Boundaries

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

###### T5

```text
at viewport 390px every read-only core route (/, /repositories/{id}, CR overview/files/diff/plan, /builds/{id}, /issues/{id}, /sessions, /agent-runs/{id}, /search, /notifications, /settings, /login, /register, code view) has document.documentElement.scrollWidth <= 390; code/diff/log blocks scroll only inside their own container
```

tests\/e2e\/responsive\-shell\.mjs

```text
npm run test:e2e
```

##### Contract tests

None.

### S5

#### Targets

tests\/e2e\/responsive\-shell\.mjs

Create

```text
Playwright spec at 390x844 asserting no horizontal overflow on core routes, drawer open/close with focus handling, active nav, unread badge, palette keyboard flow, one main per page
```

tests\/e2e\/lib\.mjs

Create

```text
shared e2e helpers (browser launch with CHROME_PATH candidates, BASE_URL, register/sign-in) extracted from core-loop.mjs
```

package\.json

Extend

```text
test:e2e chains node tests/e2e/core-loop.mjs && node tests/e2e/responsive-shell.mjs so the single npm command runs both suites
```

tests\/e2e\/responsive\-shell\.mjs

#### Verification

```text
npm run test:e2e
```

#### Supports

tests\/e2e\/core\-loop\.mjs

tests\/e2e\/lib\.mjs

None.

None.

#### Public oracle

```text
npm run test:e2e against a running kiln with a seeded user (repository, open change request, notification)
```

```text
exit code 0: core loop passes at 1440px and the responsive spec passes at 390px (no overflow, drawer/palette keyboard flows, active nav, badge, single main)
```

```text
any assertion fails or the process exits non-zero; failure screenshot written to tests/e2e/failure.png
```

##### Promises

P5

#### Prefactoring

```text
L1: extract browser-launch/register helpers from core-loop.mjs into tests/e2e/lib.mjs so both specs share one implementation; follow-up change: none, the chain in package.json is the only wiring
```

```text
core-loop.mjs steps, assertions, 1440x900 viewport and failure screenshot behavior stay identical
```

tests\/e2e\/core\-loop\.mjs

##### Verification

```text
npm run test:e2e
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

responsiveShell

tests\/e2e\/responsive\-shell\.mjs

CreateNew

```text
new spec file; no existing responsive spec to extend
```

e2eHelpers

tests\/e2e\/lib\.mjs

CreateNew

```text
new shared helper module extracted from core-loop.mjs
```

test\:e2e

package\.json\:15

Extend

```text
test:e2e script chain extended to run core-loop.mjs then responsive-shell.mjs; command name unchanged
```

chromium

tests\/e2e\/core\-loop\.mjs\:1

Reuse

```text
consulted owner: browser launch + register flow from core-loop.mjs is extracted into lib.mjs and reused by the new spec
```

##### Impact

test\-script

package\.json\:17

Changed

```text
test:e2e now runs core-loop.mjs then responsive-shell.mjs; the command name and exit-code contract are unchanged
```

test\-file

tests\/e2e\/core\-loop\.mjs

UnchangedCompatible

```text
only its launch/register prologue is extracted into lib.mjs; all steps and assertions stay
```

new\-test\-files

tests\/e2e\/responsive\-shell\.mjs

Changed

```text
new files; nothing imports them except the package.json script chain
```

new\-test\-helper

tests\/e2e\/lib\.mjs

Changed

```text
new helper module imported by both specs
```

##### Agreement

npm run test\:e2e command\: runs the Playwright suites and exits non\-zero on any failure

package\.json\:17

Producer

UnchangedCompatible

```text
the command name, exit-code contract and CI/host invocation are unchanged; only the chained file list grows
```

##### Not applicable

contract_tests

```text
S5 adds a local test script; there are no producer/consumer parties that can change apart (no wire or persisted data), so no contract test applies
```

##### Boundaries

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

###### T6

```text
the suite itself is the architectural law runner: 390px no-overflow on core routes, drawer focus handling, active nav, unread badge, palette keyboard flow, exactly one main per page
```

tests\/e2e\/responsive\-shell\.mjs

```text
npm run test:e2e
```

##### Contract tests

None.

## ADRs

- ADR\-001 Responsive shell\: md breakpoint with top bar and focus\-trapped drawer below md\; AppLayout owns the single main landmark — Proposed
