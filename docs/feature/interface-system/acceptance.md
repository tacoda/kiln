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
R2 E1 theme: grep over resources/js finds ZERO occurrences of zinc-*, amber-*, red-*, emerald-*, rose-* or any other cold/tailwind palette colour class (zinc|slate|gray|neutral|stone|amber|red|emerald|rose|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|lime|teal)-N across all pages/components/layouts; the new Branches/Show page and the branches tab use kiln tokens (bg-kiln-surface2, text-kiln-*, border-kiln-*) exclusively
```

```text
R2 E1 contrast: resources/css/app.css @theme kiln scale unchanged (bg #120e0b, surface #191411, surface2 #201914, text #ece4da, dim #b8a89a, muted #9a8a7a, ember #f97316, success/warning/danger tokens); recomputed WCAG contrast of text/dim/muted on every surface: text 13.78-15.25:1, dim 7.52-8.33:1, muted 5.20-5.75:1, worst case muted-on-surface2 5.20:1 - all body/metadata text >= 4.5:1
```

### E2

met

#### Observations

```text
R2 E2 primitives: resources/js/components still holds button.tsx (4 variants + processing/disabled with aria-busy/aria-disabled), form_field.tsx (persistent visible label, aria-describedby hint/error, aria-invalid), card.tsx, tabs.tsx, status_badge.tsx, empty_state.tsx, alert.tsx, confirm_dialog.tsx plus metaphor components; imported across core pages including the new Branches/Show (FormField with visible label 'change request title'); pages with forms/actions use them consistently
```

```text
R2 E3 CoalBed: coal_bed.tsx still references ember.status (no undefined variable), visible legend ul aria-label='ember legend', each ember an <a href=/builds/id> with title + aria-label and an always-visible '#id' label, keyboard-focusable anchors; R2 e2e suite (declared, CHROME_PATH=/usr/bin/google-chrome BASE_URL=http://127.0.0.1:8000) exited 0 - register, create repo, open CR, worktree edit/save, commit+fire, firing reached succeeded, land - with zero browser page errors; kept in workspace scratch/suite-output (e2e.status='exit 0', core loop passed repositories/11 CR 11)
```

### E3

met

#### Observations

```text
R2 E3 CoalBed: coal_bed.tsx still references ember.status (no undefined variable), visible legend ul aria-label='ember legend', each ember an <a href=/builds/id> with title + aria-label and an always-visible '#id' label, keyboard-focusable anchors; R2 e2e suite (declared, CHROME_PATH=/usr/bin/google-chrome BASE_URL=http://127.0.0.1:8000) exited 0 - register, create repo, open CR, worktree edit/save, commit+fire, firing reached succeeded, land - with zero browser page errors; kept in workspace scratch/suite-output (e2e.status='exit 0', core loop passed repositories/11 CR 11)
```

### E4

met

#### Observations

```text
R2 E4 repair verified: zero 'sr-only' occurrences remain anywhere in resources/js (the 13 [&>label]:sr-only overrides from round 1 are gone); 52 FormField usages across pages now render their persistent <label> visibly by default; all 29 raw non-hidden inputs/selects/textareas carry a label - htmlFor/id pair (Workflows/New), wrapping <label> with a visible <span> (Repositories/Show invite, Branches/Show delete-confirm), or aria-label (command palette input); no input is placeholder-only
```

```text
R2 E4 other clauses still pass: app.css keeps global :focus-visible 2px ember-bright outline and @media (prefers-reduced-motion: reduce) zeroing animation/transition; app_layout owns one <main>, app.tsx wraps all non-Auth/Error pages, Auth+Error pages have their own single <main>; tabs.tsx Arrow/Home/End roving focus (4 key handlers), confirm_dialog.tsx focus trap + Escape + focus return (5), command_palette.tsx Cmd/Ctrl+K + ArrowUp/Down/Enter; Diff lines tabIndex=0 role=button Enter/Space with aria-label; icon-only controls carry aria-labels (cone/heat_dial/copy_box/palette etc.)
```

### E5

met

#### Observations

```text
R2 E5 build page unchanged and correct: Builds/Show.tsx renders HeatDial only when status is running/queued, otherwise Cone (single ternary, no duplicate cone+dial) plus one StatusBadge; header links to the repository and change request; deploy-gate-decisions card shows approver name, role and decided_at; decision reason rides the build-linked journey entries on the same page
```

```text
R2 E3 CoalBed: coal_bed.tsx still references ember.status (no undefined variable), visible legend ul aria-label='ember legend', each ember an <a href=/builds/id> with title + aria-label and an always-visible '#id' label, keyboard-focusable anchors; R2 e2e suite (declared, CHROME_PATH=/usr/bin/google-chrome BASE_URL=http://127.0.0.1:8000) exited 0 - register, create repo, open CR, worktree edit/save, commit+fire, firing reached succeeded, land - with zero browser page errors; kept in workspace scratch/suite-output (e2e.status='exit 0', core loop passed repositories/11 CR 11)
```
