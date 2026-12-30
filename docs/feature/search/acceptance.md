# Acceptance brief: search

## Slices

### S1

##### Covers

P6

```text
GET /search?q=midneedle where the needle sits mid-line in a session line, a firing log line and a console output, each with more than 80 chars on both sides
```

```text
each hit carries excerpt_before, excerpt_match and excerpt_after centered on the first case-insensitive occurrence (~80 chars per side, ellipsis markers when truncated), with the match isolated in excerpt_match, case preserved from the text
```

```text
A user searching the logs sees each hit's excerpt centered on the match, with the match itself isolated so the page can highlight it, and long lines are bounded instead of dumped as a raw prefix
```

##### Disposition

Tested

tests\/search\.rs

each\_hits\_excerpt\_is\_centered\_on\_the\_first\_match\_and\_isolates\_the\_match\_for\_highlighting

```text
the payload contract holds while the client-rendered <mark> highlight itself is missing from the DOM, which this port cannot see without SSR; the rendered highlight is covered by the frontend types check and E2E
```

###### Obligations


##### Covers

P6

```text
GET /search?q=<img with console output containing a raw <img onerror> payload, and separately GET /search?q=<b>bold</b> against a session line containing that markup
```

```text
the payload and the markup query match literally and are carried as plain data in the hit's excerpt fields, while the raw markup never appears in the response body
```

```text
A user cannot inject markup through log text or through the search box: hostile text shows up only as inert text on the Search page
```

##### Disposition

Tested

tests\/search\.rs

markup\_in\_log\_text\_or\_in\_the\_query\_never\_reaches\_the\_response\_as\_raw\_markup

None.

###### Obligations


##### Covers

P6

```text
210 seeded generated (text, needle) cases including needle at position 0, at the very end, 1-char needle, '<script>alert(1)</script>', '%', '_', the escape character, a 100000-char single line, a needle longer than the text, and a whitespace-only query — each driven as GET /search?q=<needle> against a seeded session line
```

```text
for every non-empty trimmed needle occurring in the text, the single hit's excerpt_before, excerpt_match and excerpt_after equal the char-exact expected strings computed from the first case-insensitive occurrence (excerpt_before is '…' plus the last 80 chars of the prefix when the prefix exceeds 80 chars, else the whole prefix; excerpt_after is the first 80 chars of the suffix plus '…' when the suffix exceeds 80 chars, else the whole suffix), with each side at most 80 chars, the total bounded to 80+match+80 plus ellipsis markers, and before+match+after a substring of the text; when the needle does not occur or trims to empty, zero hits are returned
```

```text
A user searching any fragment of a very long single-line log always gets a bounded excerpt centered on the first match, and special characters in the query match literally
```

##### Disposition

Tested

tests\/search\.rs

the\_excerpt\_law\_l1\_holds\_over\_generated\_texts\_and\_needles

None.

###### Obligations












### S2

##### Covers

P7

```text
GET /search?q=quixotic, then with &repository=<name> and &type=console|sessions for each readable repository, plus &repository=kiln-secret (unreadable) and &repository=no-such-repo (unknown)
```

```text
only hits from the chosen readable repository and type are listed; the filters prop echoes the current repository and type; the counts prop carries per-type result counts under the query and repository; an unreadable or unknown repository name yields zero hits of every type and its content never appears
```

```text
A user narrows the Search page by repository and by hit type with deep-linkable URLs, sees the active filters and per-type result counts, and a repository they cannot read simply shows nothing
```

##### Disposition

Tested

tests\/search\.rs

repository\_and\_type\_query\_params\_narrow\_results\_and\_the\_page\_echoes\_filters\_and\_counts

```text
the payload contract holds while the clear-filters control itself is missing from the client-rendered DOM, which this port cannot see without SSR; the control is covered by the frontend types check and E2E
```

###### Obligations



##### Covers

P7

```text
GET /search?q=100%25 (q='100%') against lines 'progress 100% complete' and 'progress 100X complete'; GET /search?q=_ against 'foo_bar ran'; GET /search?q=%20%20100%25%20%20 (padded query)
```

```text
q='100%' matches only the literal-percent line (1 hit), q='_' matches only the literal-underscore line (1 hit), and the padded query is trimmed and still matches — % and _ never act as wildcards
```

```text
A user searching for a literal percent or underscore finds exactly the lines containing that character, and a query typed with stray spaces still works
```

##### Disposition

Tested

tests\/search\.rs

percent\_and\_underscore\_in\_the\_query\_match\_literally\_and\_the\_query\_is\_trimmed

None.

###### Obligations


##### Covers

P7

```text
GET /search?q=%20%20%20 (whitespace-only query) with a matching session line present
```

```text
200 OK with a helpful empty state: the echoed query is empty and zero hits of every type are returned even though a matching row exists, so no hit query ran
```

```text
A user who submits a blank search box gets a helpful prompt state, not a page full of every log line
```

##### Disposition

Tested

tests\/search\.rs

an\_empty\_after\_trim\_query\_shows\_a\_helpful\_state\_and\_runs\_no\_hit\_queries

None.

###### Obligations


##### Covers

P7

```text
GET /search?q=quixotic&type=bogus with a matching row present
```

```text
the request is refused with 422 Unprocessable Entity before any hit query runs; no search results render
```

```text
A user hand-editing the URL to an unknown hit type gets a refusal, not a silently unfiltered result page
```

##### Disposition

Tested

tests\/search\.rs

a\_type\_param\_outside\_the\_declared\_values\_is\_refused\_before\_any\_hit\_query\_runs

None.

###### Obligations


### S3

##### Covers

P8

```text
GET /search?q=needle with 25 matching session lines, then &page=2, then &repository=kiln-demo&type=sessions&page=2, then &page=999999 and &page=0
```

```text
page 1 shows the 20 newest hits with the per-type total 25 in counts; page 2 shows hits 21-25; pagination URLs carry q and, when present, repository and type and the page; the last page has no next link; an out-of-range page returns empty lists but keeps the count; page=0 clamps to page 1
```

```text
A user paging through search results sees 20 hits per page with working next/previous links that keep the search and filters in the URL, and always knows how many results exist instead of a silently cut-off list
```

##### Disposition

Tested

tests\/search\.rs

results\_paginate\_twenty\_per\_type\_per\_page\_with\_next\_prev\_links\_carrying\_query\_and\_filters

```text
the payload contract holds while the 'showing 20 of 25' note and the rendered next/prev buttons are missing from the client-rendered DOM, which this port cannot see without SSR; those are covered by the frontend types check and E2E
```

###### Obligations



##### Covers

P8

```text
GET /search?q=%20%20 (whitespace-only) and GET /search?q=zzz-no-match, each with a matching row present
```

```text
both return 200 with zero hits of every type, but the echoed query differs (empty versus 'zzz-no-match'), so the page renders a helpful empty-query state distinct from the no-results state
```

```text
A user who submits a blank search and a user whose search matches nothing see two different states, not the same page
```

##### Disposition

Tested

tests\/search\.rs

an\_empty\_query\_and\_a\_no\_match\_query\_render\_as\_distinct\_states

None.

###### Obligations


### S4

##### Covers

P5

```text
GET /search?q=floobnar as the owner of the repository the console command ran in, where the console output contains the fragment mid-line
```

```text
the Search page payload lists the console hit with its command, repository name, a match-centered excerpt triple, and the change request id the link points at
```

```text
A user who can read the repository sees the console hit from the change request's worktree on the Search page, with the command, the repository, the excerpt around the match, and a link to that change request
```

##### Disposition

Tested

tests\/search\.rs

a\_console\_hit\_from\_a\_change\_request\_worktree\_appears\_with\_command\_repository\_excerpt\_and\_a\_link\_to\_the\_change\_request

```text
the payload contract holds while the console section itself is missing from the client-rendered DOM, which the cargo port cannot see without SSR; the rendered section is covered by the frontend types check and E2E
```

###### Obligations


##### Covers

P5

```text
GET /search?q=quixotic as a stranger with no access to the repository holding a session line, a firing log line and a console output, all containing the fragment
```

```text
zero hits of every type and the matched log text never appears in the response; the owner and a read member each see one hit of every type
```

```text
A user without access to the repository finds nothing on the Search page, of any hit type, console included, while the owner and a read member see all three hits
```

##### Disposition

Tested

tests\/search\.rs

a\_viewer\_who\_cannot\_read\_the\_repository\_gets\_zero\_hits\_of\_every\_type\_console\_included

None.

###### Obligations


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
