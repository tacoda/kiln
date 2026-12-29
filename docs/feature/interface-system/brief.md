# Product brief: interface\-system

## Request

```text
Interface system: one kiln palette, accessible components, no broken visuals (GitHub issue tacoda/kiln#2). ## Outcome

Every screen uses one warm kiln visual language with readable contrast, shared components, and a sound accessibility baseline. The app reads as one product, not a warm editor bolted onto a cold zinc shell.

## Why now

`resources/css/app.css` defines kiln tokens, but the shell, Dashboard, Repository, ChangeRequest, Build, Issues, Settings and Auth pages use cold `zinc-*` surfaces. `zinc-600` metadata text is about 2.57:1 contrast. `CoalBed` references an undefined `status` variable. Inputs rely on placeholders, some actions are mouse-only, several pages render a second `<main>`, and motion ignores reduced-motion settings. This is the foundation every later UI issue builds on.

## Requirements

- Make the `app.css` tokens the only theme. Define the full scale in `:root` / `@theme`: background, surface, surface2, border, border-bright, text, dim, muted, ember, ember-bright, plus explicit success/warning/danger tokens. Body text and metadata must meet 4.5:1 against their surface; adjust token values as needed rather than keeping unreadable grays.
- Migrate all of `resources/js` off `zinc-*` classes to the kiln tokens. On/off, success/failure and disabled states stay distinguishable without relying on colour alone.
- Fix `components/coal_bed.tsx`: the undefined `status` reference, a visible legend/tooltips with status labels, keyboard-focusable embers, and readable labels (not hover-only).
- Add shared primitives in `resources/js/components/` and use them on every core page: Button (primary/secondary/danger/ghost, with processing/disabled state), FormField (persistent label, hint and error wired with `aria-describedby` / `aria-invalid`, type-appropriate input/textarea/select), Card/Panel, Tabs (link/URL backed), StatusBadge, EmptyState, Alert, ConfirmDialog (focus trap, Escape, focus return). Keep the existing metaphor components as part of the system.
- Accessibility baseline: every input has a persistent label (placeholder is an example, not a label); visible focus ring everywhere; keyboard operability for links, tabs, dialogs, diff line selection and palette; icon-only controls have accessible names; `@media (prefers-reduced-motion: reduce)` stops pulse/transition motion; one `<main>` landmark per page (the shell owns it); decorative art is hidden from assistive tech with meaningful alternatives.
- Build page cleanup from the UX review: do not show a cone and dial as duplicate status, show the heat dial only while a run is running, show approver name/role/reason clearly, and show repository/change-request links.

## Acceptance criteria

- [ ] No `zinc-*` colour classes remain in `resources/js` (document any justified exception).
- [ ] Core pages render on kiln tokens and use the shared primitives; contrast checked and noted in the PR.
- [ ] CoalBed bug fixed with legends/tooltips and keyboard access.
- [ ] Focus, labels, landmarks and reduced-motion checklist passes on Dashboard, Repository, ChangeRequest, Files, Diff, Build, Issue, Sessions, Search, Notifications, Settings, Auth, Error.
- [ ] `npm run types:check`, `npm run check`, `npm run build`, and `npm run test:e2e` pass.

## Out of scope

Page layout/navigation changes, mobile shell layout, new features, visual redesign of the metaphor components' core idea.

## Notes

This touches many files; merge it before parallel UI work. Later UI issues assume these primitives exist.
```

## Work

L

```text
Every screen uses one warm kiln visual language with readable contrast, shared accessible components, and a sound accessibility baseline, so the app reads as one product.
```

### Rework

None.

## Promises

### P1

Outcome

```text
One kiln theme: no zinc-* colour classes remain in resources/js; the app.css kiln tokens are the only theme and body/metadata text meets 4.5:1 contrast against its surface.
```

#### Amendment

None.

### P2

Outcome

```text
Shared primitives (Button, FormField, Card/Panel, Tabs, StatusBadge, EmptyState, Alert, ConfirmDialog) exist in resources/js/components/ and are used on every core page.
```

#### Amendment

None.

### P3

Outcome

```text
CoalBed renders without the undefined status reference, with a visible legend and tooltips, keyboard-focusable embers and readable non-hover-only labels.
```

#### Amendment

None.

### P4

Outcome

```text
Accessibility baseline passes on all core pages: persistent labels, visible focus rings, one main landmark per page, keyboard operability, named icon-only controls, prefers-reduced-motion honored.
```

#### Amendment

None.

### P5

Outcome

```text
Build page shows no duplicate cone+dial status, the heat dial only while a run is running, approver name/role/reason clearly, and repository/change-request links.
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
Kiln token scale defined in app.css (:root/@theme) with 4.5:1+ contrast for text/dim/muted on surfaces, plus success/warning/danger tokens, focus ring and reduced-motion rules
```

#### Promises

P1

#### Depends on

None.

#### Slice work

M

```text
One readable warm theme foundation
```

##### Rework

None.

### S2

```text
Shared primitives in resources/js/components: Button, FormField, Card/Panel, Tabs, StatusBadge, EmptyState, Alert, ConfirmDialog, with kiln tokens and a11y wiring
```

#### Promises

P2

#### Depends on

S1

#### Slice work

L

```text
One shared component system reused by every core page
```

##### Rework

None.

### S3

```text
All resources/js pages migrated off zinc-* classes onto kiln tokens; states distinguishable without colour alone
```

#### Promises

P1

#### Depends on

S1

S2

#### Slice work

L

```text
Every screen renders on the one kiln palette
```

##### Rework

None.

### S4

```text
CoalBed undefined status fixed with legend, tooltips, keyboard-focusable embers, readable labels; a11y baseline (labels, focus, one main, reduced-motion, icon names) across core pages
```

#### Promises

P3

P4

#### Depends on

S2

S3

#### Slice work

L

```text
Accessible, unbroken visuals on every core page
```

##### Rework

None.

### S5

```text
Build page: heat dial only while running, no duplicate cone+dial status, approver name/role/reason shown, repository/change-request links shown
```

#### Promises

P5

#### Depends on

S3

#### Slice work

M

```text
Build page reads as one clear case file
```

##### Rework

None.
