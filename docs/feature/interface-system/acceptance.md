# Acceptance brief: interface\-system

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
Every screen of the app is dressed in one warm kiln theme: no cold zinc styling remains anywhere in the app's UI, and all body and small metadata text stays readable with at least 4.5:1 contrast against its background.
```

```text
The oracle checks colour-class names and computed contrast ratios in the source, not the assembled rendered page; it does not see the perceived visual coherence and real-world readability that this row judges.
```

yes

no

None.

#### E2

##### Promises

P2

```text
Every core page is built from the same shared controls - buttons with their distinct styles plus processing and disabled states, form fields with persistent labels, cards and panels, tabs, status badges, empty states, alerts and confirm dialogs - so forms and actions look and behave consistently across the whole app.
```

```text
The oracle verifies the shared components exist and are referenced on core pages; it does not see whether pages actually render and behave consistently for a user, which is what this row judges at examine.
```

yes

no

None.

#### E3

##### Promises

P3

```text
The ember panel renders without breaking, and is understandable without a mouse: a visible legend explains the ember colours, each ember shows a readable status label on hover or keyboard focus (labels are not hover-only), and the embers can be reached and focused with the keyboard.
```

```text
The oracle checks that the broken status reference is gone and that legend/tooltip markup exists; it does not see live hover/focus rendering, actual label readability, or keyboard focus visibility on a real page.
```

yes

no

None.

#### E4

##### Promises

P4

```text
On every core page the app meets the accessibility baseline: every input has a persistent visible label (a placeholder is only an example, not a label), focus is always visibly indicated, each page exposes exactly one main landmark, links, tabs, dialogs, diff line selection and the command palette are keyboard-operable, icon-only controls have accessible names, and the reduced-motion setting stops pulse and transition motion.
```

```text
The oracle inspects markup attributes and CSS rules; it does not run a real screen reader or keyboard-only session, so genuine operability and what assistive technology actually announces are not seen by the oracle.
```

yes

no

None.

#### E5

##### Promises

P5

```text
The build page tells one clear story: the run status is shown once (no duplicate cone-and-dial status), the heat dial appears only while a run is actually running, the approver's name, role and reason are clearly shown, and links to the repository and change request are visible.
```

```text
The oracle checks rendered markup for status, approver fields and links; it does not observe live run timing - whether the heat dial is truly shown only during a running build - or how clearly the approval reads to a user.
```

yes

no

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
E1 theme: grep over resources/js finds zero 'zinc-' occurrences and zero non-kiln palette colour classes (slate/gray/red/blue/etc.) applied; applied colour classes are exclusively kiln-*/ember tokens (e.g. 152x text-kiln-muted, 95x border-kiln-border, 82x text-ember-bright); the compiled JS bundle (public/build/assets/*.js) contains no zinc class references
```

```text
E1 contrast: resources/css/app.css @theme defines the kiln scale (bg #120e0b, surface #191411, surface2 #201914, text #ece4da, dim #b8a89a, muted #9a8a7a, ember/success/warning/danger). Computed WCAG ratios of text/dim/muted on every surface: text 13.78-15.25:1, dim 7.52-8.33:1, muted 5.20-5.75:1; worst case muted-on-surface2 = 5.20:1, all >= 4.5:1
```

### E2

met

#### Observations

```text
E2 primitives: resources/js/components contains button.tsx (primary/secondary/danger/ghost variants, processing -> disabled + aria-busy + aria-disabled), form_field.tsx (persistent <label htmlFor>, hint/error wired via aria-describedby, aria-invalid, input/textarea/select), card.tsx, tabs.tsx (URL-backed links, role=tablist/tab, Arrow/Home/End roving focus), status_badge.tsx, empty_state.tsx, alert.tsx, confirm_dialog.tsx (focus trap, Escape, focus return); pages with forms/actions import them (Dashboard, Repositories/Show, Builds/Show, ChangeRequests Show/Files/Diff, Settings, Auth Login/Register, Search, Workflows/New, Notifications); list-only pages (ChangeRequests/Index, Issues/Index) are kiln-token link lists
```

```text
E3/E2 user-level: the project's declared e2e suite (npm run test:e2e via nwdes examine suite e2e, CHROME_PATH=/usr/bin/google-chrome BASE_URL=http://127.0.0.1:8000) exited 0: register -> create repository -> open change request -> worktree edit -> save -> commit & fire checks -> firing reached 'succeeded' -> land on trunk, with zero browser page errors; kept output in workspace scratch/suite-output (e2e.status = 'exit 0'). Repository page with CoalBed rendered in this loop with no pageerror
```

### E3

met

#### Observations

```text
E3 CoalBed: components/coal_bed.tsx references ember.status (no undefined status variable), renders a visible legend (ul aria-label='ember legend' with passed/failed/other swatches), each ember is an <a href=/builds/id> with title and aria-label ('firing #id, status: title') plus an always-visible '#id' text label, and embers are keyboard-focusable anchors; empty state renders 'a cold kiln'
```

```text
E3/E2 user-level: the project's declared e2e suite (npm run test:e2e via nwdes examine suite e2e, CHROME_PATH=/usr/bin/google-chrome BASE_URL=http://127.0.0.1:8000) exited 0: register -> create repository -> open change request -> worktree edit -> save -> commit & fire checks -> firing reached 'succeeded' -> land on trunk, with zero browser page errors; kept output in workspace scratch/suite-output (e2e.status = 'exit 0'). Repository page with CoalBed rendered in this loop with no pageerror
```

### E4

unmet

#### Observations

```text
E4 gap (visible labels): 13 FormField inputs render their label visually hidden via className '[&>label]:sr-only' so a sighted user sees only the placeholder: Dashboard.tsx mirror forge/remote/token/branch (lines ~181-206), Repositories/Show.tsx issue title (~222), change-request title (~262), env KEY=value textarea (~378), environment (~408), Builds/Show.tsx reject reason (~501), ChangeRequests/Diff.tsx comment anchor textarea (~139), ChangeRequests/Files.tsx new_path/commit/path inputs (~277,326,417,448). E4 requires a persistent VISIBLE label and says a placeholder is only an example, not a label
```

```text
E4 baseline passes: app.css has a global :focus-visible 2px ember-bright outline and a @media (prefers-reduced-motion: reduce) block zeroing animation/transition; app_layout.tsx owns exactly one <main> and app.tsx wraps every non-Auth/non-Error page in it (Auth/Login, Auth/Register, Error each render their own single <main>); tabs.tsx ArrowLeft/Right/Home/End roving focus; confirm_dialog.tsx traps Tab/Shift+Tab, Escape cancels, focus returns to opener; command_palette.tsx opens on Cmd/Ctrl+K with ArrowUp/Down/Enter; Diff.tsx diff lines are tabIndex=0 role=button with Enter/Space and aria-label; 16 aria-label sites across components/pages and no icon-only button lacks a name (sampled submit buttons all carry text)
```

product_violation

#### Waiver

None.

### E5

met

#### Observations

```text
E5 build page: Builds/Show.tsx renders one status instrument via a ternary - HeatDial only when build.status is running/queued, otherwise Cone - plus a single StatusBadge (no duplicate cone+dial); header links to the repository and, when present, the change request; the deploy-gate-decisions card lists each decided gate with a StatusBadge, approver name, role and decided_at; rejection reasons ride the build-linked journey entries rendered on the same page; the approve form collects no reason (reason field exists only on the reject form)
```

```text
E3/E2 user-level: the project's declared e2e suite (npm run test:e2e via nwdes examine suite e2e, CHROME_PATH=/usr/bin/google-chrome BASE_URL=http://127.0.0.1:8000) exited 0: register -> create repository -> open change request -> worktree edit -> save -> commit & fire checks -> firing reached 'succeeded' -> land on trunk, with zero browser page errors; kept output in workspace scratch/suite-output (e2e.status = 'exit 0'). Repository page with CoalBed rendered in this loop with no pageerror
```
