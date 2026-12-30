# Architecture brief: search

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Query semantics: q is trimmed server-side; an empty-after-trim query renders a helpful empty state and runs no hit queries; the trimmed query is matched as a literal case-insensitive substring by escaping the escape character, % and _ and binding it as a parameter to ILIKE with an ESCAPE clause, so % and _ match literally and no SQL is string-built from input.
```
Governed slices: S1, S2, S3, S4

#### D2

```text
Excerpts are computed server-side as a triple (excerpt_before, excerpt_match, excerpt_after) centered on the first case-insensitive occurrence, about 80 chars before and after, with ellipsis markers when truncated; Search.tsx renders them as React text nodes with <mark> around the match only, so all HTML is escaped and neither log text nor the query can inject markup; dangerouslySetInnerHTML is never used.
```
Governed slices: S1, S4

#### D3

```text
Performance and scope: the existing pg_trgm GIN indexes on agent_session_lines.content, build_steps.output and console_runs.output are reused with no new indexes; every hit query stays a parameterized query! macro call with the readable-repository id list bound as a parameter, and the readable scope stays in the WHERE clause of every hit type.
```
Governed slices: S1, S2, S3, S4

#### D4

```text
No formal model for this M-sized feature: it is one read-only GET plus pure excerpt/escape helpers - no shared mutable state across actors, no multi-step protocol, no concurrency or crash window, no liveness claim; the excerpt law is covered by a seeded property test in tests/search.rs instead of a Quint or TLA+ model.
```
Governed slices: S1, S2, S3, S4

### Constraints

#### K1

```text
Security constraints: readable-repository scope in every hit query; the repository filter resolves only within readable ids (an unreadable or unknown name yields zero hits and no existence leak); parameterized queries only; LIKE metacharacters escaped; rendering via escaped text nodes only; tests must cover permission scoping for all hit types and HTML/LIKE special characters.
```
Governed slices: S1, S2, S3, S4

#### K2

```text
Filter and pagination state lives in the URL (q, repository, type, page) so every view is deep-linkable; the page echoes the current filters, per-type result counts, a clear-filters control, and next/prev links that carry q and filters.
```
Governed slices: S2, S3

#### K3

```text
An empty-after-trim query renders a helpful empty state distinct from the no-results state; truncation is always indicated with counts, never silent.
```
Governed slices: S1, S2, S3

### Reuse

None.

### Impact

None.

### Agreement

Search page Inertia props\: q\, filters\, counts\, session\_hits\, log\_hits\, console\_hits\, pagination

src\/http\/handlers\/search\.rs \(serde hit structs \+ props\!\) paired with resources\/js\/pages\/Search\.tsx \(Props type\)

Producer

Migrated

```text
props gain console_hits, filters, counts, the excerpt triple fields and pagination; the producer changes in the same commit as the consumer
```

Search page Inertia props\: q\, filters\, counts\, session\_hits\, log\_hits\, console\_hits\, pagination

src\/http\/handlers\/search\.rs \(serde hit structs \+ props\!\) paired with resources\/js\/pages\/Search\.tsx \(Props type\)

Consumer

Migrated

```text
Search.tsx Props type is extended to consume console_hits, filters, counts, pagination and renders the excerpt triple with <mark>; TS types mirror the serde structs
```

### Not applicable

contract_tests

```text
The only shared contract touched is the Inertia props pair between search.rs (producer) and Search.tsx (consumer); both live in one deployable and change in the same commit, and the props are per-request, not persisted or wire data outliving the producer, so no contract test (nw-code-design-oo section 7.3); the producer/consumer agreement is recorded instead
```

### Boundaries

```text
GET /search -> search::show (src/routes/web.rs:106, authenticated)
```

#### Driven ports

```text
postgres via parameterized query! in src/http/handlers/search.rs over agent_session_lines, build_steps, console_runs
```

```text
Inertia render of page Search -> resources/js/pages/Search.tsx
```

```text
the handler depends on postgres and the Inertia renderer; Search.tsx depends only on the props; tests drive GET /search
```

#### Failures

None.

### Observations

```text
Inertia props are embedded as JSON in the HTML page and forward slashes appear escaped in the response body, so tests match hrefs in their escaped form (the json_href pattern in tests/history.rs)
```

string

```text
whether a reader sees the escaped or raw JSON form
```

```text
Postgres strpos/substr on text count characters while JS string indices count UTF-16 code units, so the excerpt split is computed entirely server-side and shipped as three separate fields; no offset arithmetic happens in the browser
```

design fact

```text
astral-plane code points are never split mid-codepoint because no browser-side splitting exists
```

### Equality

case\-insensitive literal substring match

```text
a row passes the WHERE ILIKE escaped-literal filter iff strpos(lower(text), lower(trimmed q)) > 0; the filter and the excerpt centering use the same first occurrence, so every returned hit's excerpt contains the match the filter matched
```

### Constructors

escape\_like\_literal

fn escape\_like\_literal\(literal\: \&str\) \-\> String \- escapes the escape character\, \% and \_ for ILIKE with ESCAPE clause

excerpt\_around\_match

SQL SELECT in src\/http\/handlers\/search\.rs\: strpos\(lower\(col\)\, lower\(lit\)\) yields excerpt\_before\, excerpt\_match\, excerpt\_after \(about 80 chars each side\, ellipsis marker on truncation\)\; carried as fields on SessionHit\, LogHit\, ConsoleHit

### Laws

None.

### Refuted

```text
Excerpt is the first 240 chars of the text (left(text,240)); only % is stripped from the query so _ stays a wildcard; console_hits is returned by the handler but dropped by Search.tsx
```

```text
prefix excerpt ignores the match position; removing % alone misses _ and the escape character; the Props type lacked console_hits
```

```text
q='a_b' matches the line 'axb' although literal semantics are required; a needle mid-line yields an excerpt without the match; a console hit never renders
```

### Claims

#### C1

```text
Log, session or console text, and the query itself, can never inject markup into the Search page DOM
```

```text
script execution or session theft in the viewer's browser
```

resources\/js\/pages\/Search\.tsx

```text
arbitrary q query param and arbitrary stored log/session/console text
```

excerpt shipped as excerpt\_before\/excerpt\_match\/excerpt\_after text fields\; the page renders them as React text nodes with \<mark\> around the match\; no dangerouslySetInnerHTML anywhere in the page

browser DOM

```text
GET /search with q and log text containing markup: the payload appears only as text, never as elements
```

```text
none open: Inertia props are JSON-encoded into the page and SSR runs the same React render; there is no innerHTML path in Search.tsx
```

#### C2

```text
Every hit type returns rows only from repositories the viewer can read
```

```text
cross-user disclosure of transcripts, logs or console output
```

src\/http\/handlers\/search\.rs \(readable\_repositories plus the WHERE IN scope\)

```text
q, repository and type query params of an authenticated viewer
```

readable ids computed from owned repositories plus memberships\; all three hit queries filter repository\_id IN \(bound id list\)\; the repository name filter is resolved only within that set

Search page props

```text
tests/search.rs: a viewer without access gets zero hits of every type, console included
```

```text
none open: no query path skips the IN filter; a crafted repository name cannot enumerate unreadable repositories (empty result, no existence signal)
```

### States

Admitted

```text
q: any string, trimmed server-side (empty after trim -> helpful empty state); page: unsigned integer, values below 1 clamp to 1; type: one of all|sessions|logs|console, anything else refused by validation; repository: any name string, resolved only within the readable repository id set
```

src\/http\/handlers\/search\.rs

Excluded

```text
unreadable repository ids in any hit query; LIKE wildcards acting as wildcards; unescaped markup in rendered output; silent truncation without a count
```

None.

Unknown

```text
date-range filter (from/to) semantics: deferred, additive later; not part of this design
```

None.

### Models

None.

### Closure

```text
search feature design
```

Safety

Pass

DesignedNotBuilt

```text
permission-scoping and no-markup-injection claims with their constructors and bypass analysis; runtime evidence lands when tests/search.rs runs during craft
```

##### Evidence

None.

```text
search feature design
```

Inhabitation

Pass

DesignedNotBuilt

```text
valid query values exist (q set, type=all, page=1, repository=a readable name); escape_like_literal and excerpt_around_match are total over their admitted domains
```

##### Evidence

None.

```text
search feature design
```

PublicReachability

Pass

DesignedNotBuilt

```text
GET /search is wired at src/routes/web.rs:106 behind authentication and all three hit types reach the page through the props
```

##### Evidence

None.

```text
search feature design
```

Liveness

Pass

DesignedNotBuilt

```text
no liveness claim: the feature is a synchronous read-only GET; nothing must eventually happen
```

##### Evidence

None.

### Risks

#### Y1

Stressor

```text
very long single-line console or step-log output (up to megabytes in one row)
```

```text
the excerpt is bounded to about 80 chars plus match plus 80 chars plus ellipsis markers, so the response stays small
```

```text
the full text stays in the database and on its own run/change-request page
```

```text
shipping whole lines or an unbounded prefix of a huge line
```

```text
the per-type COUNT still scans all matched rows; the trigram GIN index bounds that scan; no new index added
```

src\/http\/handlers\/search\.rs

#### Y2

Bypass

```text
hand-crafted URLs: repository naming an unreadable repository, page=999999, type=console, q containing % or _
```

```text
readable scope, literal LIKE semantics and clamped pagination hold for any URL the browser can send
```

```text
empty result sets and a truncation note on out-of-range pages
```

```text
existence leaks about unreadable repositories, wildcard matching, silent truncation
```

```text
none known; covered by tests/search.rs permission and special-character tests
```

src\/http\/handlers\/search\.rs

#### Y3

SinglePointOfFailure

```text
search::show is a single handler serving all three hit types
```

```text
the page is read-only; a database error yields a 500 with no partial or cross-scope data rendered
```

```text
retry by reloading the URL (all state is in the URL)
```

```text
silently wrong results
```

```text
no caching: every search re-queries, acceptable at this scale
```

src\/http\/handlers\/search\.rs

### Architectural tests

#### T1

```text
Readable-repository scope for all hit types including console; safe match-centered <mark> excerpts with escaped HTML; literal LIKE semantics; URL-carried filters and pagination
```

tests\/search\.rs

```text
cargo test --test search -- --test-threads=1
```

### Contract tests

None.

## Slices

### S1

#### Targets

tests\/search\.rs

Extend

None.

src\/http\/handlers\/search\.rs

Extend

None.

resources\/js\/pages\/Search\.tsx

Extend

None.

tests\/search\.rs

#### Verification

```text
cargo test --test search -- --test-threads=1
npm run types:check
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /search?q=<needle appearing mid-line> in a session line, step log, or console output
```

```text
each hit's excerpt is centered on the first match (~80 chars before/after) and the match is highlighted with <mark>; log HTML and the query are escaped
```

```text
the excerpt is a raw prefix of the text, the match is not marked, or markup from the log/query is injected unescaped
```

##### Promises

P6

#### Prefactoring

```text
None - replace left(text,240) with the match-centered substr in the same SELECT statements; no new module
```

```text
ORDER BY id DESC and the existing LIMIT structure per query
```

tests\/search\.rs

##### Verification

```text
cargo test --test search -- --test-threads=1
```

#### Records

##### Decisions

```text
All three hit structs carry excerpt_before, excerpt_match and excerpt_after computed in SQL from the first case-insensitive occurrence (strpos(lower(col), lower(lit))) with about 80 chars each side and an ellipsis marker on truncation; Search.tsx renders before + <mark>match</mark> + after as plain text nodes, which bounds long single-line logs and keeps every byte escaped
```

##### Constraints

None.

##### Reuse

gin\_trgm\_ops

database\/migrations\/2026\_12\_09\_140000\_add\_search\_to\_logs\.rs\:9

Reuse

```text
The pg_trgm GIN indexes on agent_session_lines.content and build_steps.output already answer substring ILIKE; the slice reuses them with no new index
```

ILIKE

src\/http\/handlers\/search\.rs\:92

Reuse

```text
The parameterized ILIKE query! calls already bind every value as a parameter; the slice keeps them and changes only the SELECT expressions to the match-centered excerpt
```

FormField

resources\/js\/pages\/Search\.tsx\:4

Reuse

```text
The existing form components render the search box; the slice only changes how excerpts render
```

##### Impact

handler

src\/http\/handlers\/search\.rs

Changed

```text
Each SELECT computes strpos-based excerpt_before/match/after instead of left(text,240)
```

page

resources\/js\/pages\/Search\.tsx

Changed

```text
Renders the excerpt triple with a <mark> around the match as escaped text nodes; no innerHTML
```

tests

tests\/search\.rs

Changed

```text
Adds the excerpt oracle (F25/F26, falsifier F27) plus the seeded property test for the excerpt law
```

##### Agreement

None.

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

###### L1

```text
For every non-empty trimmed needle that occurs in a text, excerpt_around_match returns before/match/after where match is the first case-insensitive occurrence, each side is at most 80 chars, the total is at most 80+match+80 plus ellipsis markers, and before+match+after is a substring of the text; when the needle does not occur, no hit is returned
```

Invariant

Application

src\/http\/handlers\/search\.rs \(excerpt\_around\_match\)

###### Treatment

Broad

###### Generator

```text
texts: unicode strings up to 100000 chars including markup-looking payloads, %, _, the escape character, newlines and single-line logs; needles: substrings of the text at start/middle/end plus adversarial literals absent from the text
```

text \<\= 100000 chars\, needle \<\= 200 chars\, 200 generated cases

seeded LCG\, seed printed with any failure\; the must\-include list runs on every execution

###### Must include

```text
needle at position 0
```

```text
needle at the very end
```

```text
1-char needle
```

```text
needle '<script>alert(1)</script>'
```

```text
needle '%'
```

```text
needle '_'
```

```text
needle containing the escape character
```

```text
100000-char single line
```

```text
needle longer than the text (no-hit case)
```

```text
query that trims to empty
```

not applicable \(flat strings\)

```text
on failure, halve text and needle (drop the second half, then every other char) and replay the printed seed
```

```text
reference split computed independently by scanning char_indices of the lowercased text; the triple and the bounds are compared against it
```

```text
any case where the match is missing from the excerpt, a side exceeds 80 chars, the total exceeds its bound, or the triple is not a substring of the text
```

###### Evidence

tests\/search\.rs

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
Every hit's excerpt is centered on the first match (~80 chars before/after), the match is highlighted with <mark>, and log HTML plus the query are escaped (F25/F26; falsifier F27: raw prefix, unmarked match, or injected markup)
```

tests\/search\.rs

```text
cargo test --test search -- --test-threads=1
```

##### Contract tests

None.

### S2

#### Targets

tests\/search\.rs

Extend

None.

src\/http\/handlers\/search\.rs

Extend

None.

resources\/js\/pages\/Search\.tsx

Extend

None.

tests\/search\.rs

#### Verification

```text
cargo test --test search -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /search?q=...&repository=<name>&type=console (and type=sessions/logs/all) with % or _ in q
```

```text
only hits from the readable chosen repository and type are listed; the current filters, result counts, and a clear-filters control render; q is trimmed; % and _ match literally; an empty query shows a helpful state
```

```text
hits from other repositories or types appear, filters/counts are missing, or % / _ act as wildcards
```

##### Promises

P7

#### Prefactoring

```text
None - extend SearchQuery in place; the ad-hoc percent-strip is removed as part of this slice, not prefactored out
```

```text
trimming of q and parameterized binding of every value
```

tests\/search\.rs

##### Verification

```text
cargo test --test search -- --test-threads=1
```

#### Records

##### Decisions

```text
SearchQuery gains repository (a name) and type (one_of all|sessions|logs|console, default all); the repository name resolves only within the readable id set, so an unknown or unreadable name yields zero hits and leaks no existence; the page echoes filters, per-type counts and a clear-filters control; a date-range filter is deferred as an additive from/to later
```

##### Constraints

None.

##### Reuse

historyUrl

resources\/js\/pages\/Repositories\/History\.tsx\:43

Reuse

```text
The History tab already builds deep-linkable filter URLs with historyUrl and echoes filter state with a clear control; the search slice applies the same pattern with repository and type
```

HistoryQuery

src\/http\/handlers\/history\.rs\:11

Reuse

```text
The one_of-validated query struct pattern from HistoryQuery is reused for the new type param (all|sessions|logs|console)
```

##### Impact

handler

src\/http\/handlers\/search\.rs

Changed

```text
SearchQuery gains repository/type; queries gain the repository intersection and per-type filter; counts are computed; the old replace('%','') hack is replaced by escape_like_literal
```

page

resources\/js\/pages\/Search\.tsx

Changed

```text
Filter controls (repository select limited to readable repos, type tabs) and the counts/clear UI render from the filters and counts props
```

tests

tests\/search\.rs

Changed

```text
Adds the filter oracle (F29/F30, falsifier F31) including % and _ literal matching and permission scoping
```

##### Agreement

None.

##### Not applicable

None.

##### Boundaries

```text
GET /search?q=...&type=<value outside all|sessions|logs|console> -> search::show (src/routes/web.rs:106)
```

###### Driven ports

```text
none reached: Query validation refuses before any hit query runs
```

```text
validation at the driving port precedes every driven port
```

###### Failures

####### B1

```text
type query param outside all|sessions|logs|console
```

Refusal

```text
Query validation (one_of) refuses with a 422 before any hit query runs
```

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
Only hits from the chosen readable repository and type are listed; current filters, result counts and a clear-filters control render; q is trimmed; % and _ match literally; an empty query shows a helpful state (F29/F30; falsifier F31: other repos/types appear, filters/counts missing, or % _ act as wildcards)
```

tests\/search\.rs

```text
cargo test --test search -- --test-threads=1
```

##### Contract tests

None.

### S3

#### Targets

tests\/search\.rs

Extend

None.

src\/http\/handlers\/search\.rs

Extend

None.

resources\/js\/pages\/Search\.tsx

Extend

None.

tests\/search\.rs

#### Verification

```text
cargo test --test search -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /search?q=<needle matching >20 hits of one type>&page=2
```

```text
page 2 shows hits 21-40 of that type, next/prev links carry the query and filters in the URL, a truncation note appears when more hits exist, and no-results differs from empty-query
```

```text
all hits render on one page silently, page param is ignored, or next/prev drop the query/filters
```

##### Promises

P8

#### Prefactoring

```text
None - LIMIT/OFFSET and COUNT extend the existing queries in place
```

```text
stable ORDER BY id DESC so pages do not overlap or skip rows
```

tests\/search\.rs

##### Verification

```text
cargo test --test search -- --test-threads=1
```

#### Records

##### Decisions

```text
A page query param (1-based, clamped to at least 1) paginates each hit type at 20 per page via LIMIT 20 OFFSET (page-1)*20 plus a per-type total count; next/prev are URLs carrying q, repository, type and page; truncation renders as showing 20 of N; the empty-query state and the no-results state render differently
```

##### Constraints

None.

##### Reuse

with\_query\_string

src\/http\/handlers\/history\.rs\:66

Reuse

```text
The History tab already keeps the URL query string on pagination links; the search slice reuses the same URL-carried page pattern for the three hit lists
```

paginate

src\/http\/handlers\/history\.rs\:64

Reuse

```text
The paginate(PER_PAGE) pattern is reused as LIMIT/OFFSET per hit type with a count so truncation is never silent
```

##### Impact

handler

src\/http\/handlers\/search\.rs

Changed

```text
LIMIT 20 becomes LIMIT 20 OFFSET (page-1)*20 with a per-type COUNT so truncation is indicated
```

page

resources\/js\/pages\/Search\.tsx

Changed

```text
Next/prev links per section carry q and filters; counts and the showing-X-of-Y note render; empty vs no-results states differ
```

tests

tests\/search\.rs

Changed

```text
Adds the pagination oracle (F33/F34, falsifier F35) including next/prev link contents and the two distinct empty states
```

##### Agreement

None.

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

###### T4

```text
Page 2 shows hits 21-40 of a type, next/prev links carry the query and filters in the URL, a truncation note appears when more hits exist, and no-results differs from empty-query (F33/F34; falsifier F35: all hits on one page silently, page ignored, or links dropping query/filters)
```

tests\/search\.rs

```text
cargo test --test search -- --test-threads=1
```

##### Contract tests

None.

### S4

#### Targets

tests\/search\.rs

Create

None.

src\/http\/handlers\/search\.rs

Extend

None.

resources\/js\/pages\/Search\.tsx

Extend

None.

tests\/search\.rs

#### Verification

```text
cargo test --test search -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /search?q=<fragment of console output> as a user who can read the change request's repository
```

```text
the rendered Search page lists the console hit with its command, repository, excerpt, and a link to /change-requests/<id>
```

```text
the console hit is absent, or its link does not point at the change request
```

##### Promises

P5

#### Prefactoring

```text
None - extend the existing handler query and page in place; no extraction before this slice lands
```

```text
readable-repository WHERE scope, parameterized query! binding, route wiring
```

tests\/search\.rs

##### Verification

```text
cargo test --test search -- --test-threads=1
```

#### Records

##### Decisions

```text
Console hits render as their own section after run logs: command, repository name, match-centered excerpt, and a Link to /change-requests/{change_request_id}; the page Props gain console_hits, which the handler already returns
```

##### Constraints

None.

##### Reuse

readable\_repositories

src\/http\/handlers\/search\.rs\:46

Reuse

```text
The scoped readable-repository id list already exists and is correct; the console slice reuses it unchanged for the console query's WHERE IN clause
```

console\_hits

src\/http\/handlers\/search\.rs\:115

Reuse

```text
The parameterized console_hits query! over console_runs joined to change_requests and repositories already exists; only the page drops it today, so rendering is what changes
```

##### Impact

handler

src\/http\/handlers\/search\.rs

Changed

```text
ConsoleHit carries the excerpt triple instead of left(output,240); change_request_id already selected for the link
```

page

resources\/js\/pages\/Search\.tsx

Changed

```text
Props gain console_hits and a console section with command, excerpt and a link to /change-requests/<id>
```

tests

tests\/search\.rs

Changed

```text
The slice creates tests/search.rs with the console-hit public oracle (stimulus F21, expected F22, falsifier F23)
```

##### Agreement

None.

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

###### T2

```text
A console hit from a change-request worktree appears on the Search page with command, excerpt, repository and a link to /change-requests/<id> for a viewer who can read the repository (F21/F22; falsifier F23: hit absent or link wrong)
```

tests\/search\.rs

```text
cargo test --test search -- --test-threads=1
```

##### Contract tests

None.

## ADRs

None.
