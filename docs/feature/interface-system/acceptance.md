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

None.
