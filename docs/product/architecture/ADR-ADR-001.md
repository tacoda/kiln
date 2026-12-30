# ADR\-001 Responsive shell\: md breakpoint with top bar and focus\-trapped drawer below md\; AppLayout owns the single main landmark
Status: Proposed

## Context

```text
The fixed w-56 sidebar and ml-56 main (app_layout.tsx) overflow every page at 390px; there was no active nav state, unread badge, or dialog focus management (issue tacoda/kiln#5).
```

## Decision

```text
Below Tailwind md (768px) the sidebar is replaced by a top bar whose menu button opens a drawer (useFocusTrap in resources/js/lib/focus.ts: trap, Escape, focus return); at md and up the sidebar layout is unchanged. AppLayout owns the only <main> (id main-content, tabIndex -1) with a skip-to-content link; app.tsx excludes Auth/* and Error which keep their own single main; focus moves to #main-content after Inertia navigation.
```

## Alternatives

```text
Hamburger-only without focus trap (fails P1/P3 keyboard requirement); off-canvas sidebar kept at all widths (wastes 224px of a 390px viewport); per-page main elements (breaks the single-landmark law).
```

## Consequences

```text
One shared focus-trap owner couples drawer and palette (recorded single-point-of-failure risk); pages must not render their own main (enforced only by the e2e architectural law, not at compile time); an extra indexed COUNT per request in share() for unread_count.
```
