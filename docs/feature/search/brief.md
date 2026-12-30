# Product brief: search

## Request

```text
## Outcome

One search box finds agent transcripts, firing logs and console output across repositories you can read, shows the matching context, and lets you narrow by repository and type.

## Why now

The backend already returns `console_hits` but `Search.tsx` drops them; excerpts are the first 240 characters of the text rather than around the match; there are no filters or pagination. Review T-08/I-3 and plan R18/R19 remain open.

## Requirements

- Display console hits in the Search page with command, match excerpt, repository, and link to the change request/console context.
- Excerpts centered on the first match (e.g., ~80 chars before/after) with a safe highlighted `<mark>` rendering (escape HTML; never inject query as HTML). Handle long single-line logs safely.
- Filters via query params: repository (only readable repos), type (all/sessions/logs/console), and maybe date range if cheap; show current filter state, clear filters, result counts. Pagination with page size (e.g., 20 per type or combined) and next/prev; no silent hard limits without indication.
- Query handling: trim whitespace, treat `%`/`_` safely for LIKE (literal search semantics); empty query shows helpful state; no results state distinct from empty query; enforce readable-repository scope for all hit types (existing).
- Keep search fast enough for trigram-indexed substring matching; add indexes if needed (pg_trgm exists). Use server-side parameterized queries.
- Tests: console hits rendered/present; excerpt includes the match with expected context; filters and pagination; permission scoping; special characters/HTML escaped; empty/no-result states.

## Acceptance criteria

- [ ] Console hits appear with correct links.
- [ ] Match-centered, highlighted excerpts; safe escaping.
- [ ] Repository/type filters and pagination work via URL.
- [ ] Permissions/security tests pass; types/check/build/E2E pass.

## Out of scope

Code search (`#33`), semantic/ranking search, saved searches, highlighting entire log page.

## Dependencies

Independent; coordinates with code search `#33` if the search page gains a code tab.
```

## Work

M

```text
Find
```

### Rework

None.

## Promises

### P1

Outcome

```text
One search box returns session, log, and console hits from only the repositories the viewer can read, each hit carrying its matching context, repository, and a link to the run, change request, or console it came from.
```

#### Amendment

None.

### P2

Scenario

```text
Match-centered highlighted excerpts
```

```text
a query matches a transcript, step log, or console output line
```

```text
the Search page renders the hit
```

```text
the excerpt is centered on the first match (~80 characters before and after) and the match is shown highlighted in a <mark>, with all HTML escaped so log text or the query can never inject markup
```

#### Amendment

None.

### P3

Scenario

```text
Repository and type filters
```

```text
the URL carries repository and/or type query params and a query
```

```text
the Search page loads
```

```text
results narrow to that repository (among readable repositories only) and hit type, the current filter state and result counts are shown, filters can be cleared, the query is trimmed, and % and _ in the query match literally
```

#### Amendment

None.

### P4

Scenario

```text
Pagination
```

```text
a query with more hits than one page
```

```text
the URL carries a page param
```

```text
each hit type paginates (20 per page) with next/previous navigation via URL, truncation is indicated rather than silent, an empty query shows a helpful empty state distinct from the no-results state
```

#### Amendment

None.

### P5

Outcome

```text
P1
```

#### Amendment

None.

### P6

Outcome

```text
P2
```

#### Amendment

None.

### P7

Outcome

```text
P3
```

#### Amendment

None.

### P8

Outcome

```text
P4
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

### S4

```text
Console hits from change-request worktrees appear on the Search page with command, excerpt, repository, and a link to the change request
```

#### Promises

P5

#### Depends on

None.

#### Slice work

None.

### S1

```text
Every hit's excerpt is centered on the first match with the match highlighted safely
```

#### Promises

P6

#### Depends on

S4

#### Slice work

None.

### S2

```text
Repository and type query params narrow results, show filter state, counts, and a way to clear; queries are trimmed and LIKE-special characters match literally
```

#### Promises

P7

#### Depends on

S4

#### Slice work

None.

### S3

```text
Results paginate 20 per type per page via URL with next/prev, truncation is shown, and empty query and no-results render distinct states
```

#### Promises

P8

#### Depends on

S4

#### Slice work

None.
