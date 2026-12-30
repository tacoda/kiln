# Architecture brief: search

## Paradigm

object_oriented

## Shared records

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

None.

#### Records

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

None.

#### Records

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

None.

#### Records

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

None.

#### Records

None.

## ADRs

None.
