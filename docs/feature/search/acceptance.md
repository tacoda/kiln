# Acceptance brief: search

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

P5

```text
One search box returns session, log, and console hits from only the repositories the viewer can read, each hit carrying its matching context, repository, and a link to the run, change request, or console it came from.
```

```text
The promise's oracle does not see the negative case: hits from repositories the viewer cannot read must never appear or leak their existence, including when a crafted URL names an unreadable repository.
```

yes

None.

None.

#### E2

##### Promises

P2

P6

```text
When a query matches a transcript, step log, or console output line and the Search page renders the hit, the excerpt is centered on the first match (~80 characters before and after) and the match is shown highlighted in a <mark>, with all HTML escaped so log text or the query can never inject markup.
```

```text
The promise's oracle does not see the hostile-input case: markup in log text or in the query must render as inert text rather than injecting HTML, and a very long single-line log must still excerpt around the match instead of falling back to a raw prefix.
```

yes

None.

None.

#### E3

##### Promises

P3

P7

```text
When the URL carries repository and/or type query params and a query, the Search page narrows results to that repository (among readable repositories only) and hit type, shows the current filter state and result counts, offers a way to clear filters, trims the query, and treats % and _ in the query literally.
```

```text
The promise's oracle does not see the hostile-URL case: a repository param naming an unreadable repository must not widen the scope or leak, and % and _ in the query must not act as wildcards.
```

yes

None.

None.

#### E4

##### Promises

P4

P8

```text
When a query has more hits than one page and the URL carries a page param, each hit type paginates 20 per page with next/previous navigation via URL, truncation is indicated rather than silent, and an empty query shows a helpful empty state distinct from the no-results state.
```

```text
The promise's oracle does not see out-of-range input: a page param beyond the last page must indicate truncation rather than silently clamp, and the empty-query empty state must remain distinguishable from the no-results state.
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
