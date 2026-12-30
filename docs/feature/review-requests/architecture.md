# Architecture brief: review\-requests

## Paradigm

object_oriented

## Shared records

None.

## Slices

### S1

#### Targets

tests\/review\_policy\.rs

Create

None.

src\/workflows\/definition\.rs

Extend

None.

src\/workflows\/declared\_review\.rs

Extend

None.

src\/actions\/land\_change\_request\.rs

Extend

None.

tests\/review\_policy\.rs

#### Verification

```text
cargo test --test review_policy -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /change-requests/{id}/lands with .kiln/workflows/ci.toml declaring [review] approvals = 2
```

```text
Landing refused naming approvals 0 of 2 until two distinct non-author approvals at the tip; an agent report on the passing firing fills one slot when agent = true
```

```text
A workflow with an unknown [review] key parses fine, or landing succeeds with fewer than N current approvals
```

##### Promises

P5

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

database\/migrations\/2026\_12\_13\_000000\_create\_change\_request\_review\_requests\_table\.rs

Create

None.

src\/models\/change\_request\_review\_request\.rs

Create

None.

src\/http\/handlers\/change\_request\_reviews\.rs

Create

None.

tests\/review\_requests\.rs

Create

None.

src\/routes\/web\.rs

Extend

None.

src\/http\/handlers\/change\_requests\.rs

Extend

None.

src\/actions\/record\_journey\.rs

Extend

None.

tests\/review\_requests\.rs

#### Verification

```text
cargo test --test review_requests -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /change-requests/{id}/reviews with reviewer_ids = [r1, r2]
```

```text
Two review request rows exist, only r1 and r2 received a notification linking the change request, the CR page lists both as requested; withdrawing removes the row
```

```text
The author or a read-only member is accepted as reviewer, or a non-requested member is notified
```

##### Promises

P6

#### Prefactoring

None.

#### Records

None.

### S3

#### Targets

database\/migrations\/2026\_12\_13\_000001\_extend\_change\_request\_approvals\_with\_decisions\.rs

Create

None.

src\/http\/handlers\/change\_request\_decisions\.rs

Create

None.

tests\/review\_decisions\.rs

Create

None.

src\/models\/change\_request\_approval\.rs

Extend

None.

src\/http\/handlers\/change\_request\_approvals\.rs

Extend

None.

src\/actions\/land\_change\_request\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

tests\/review\_decisions\.rs

#### Verification

```text
cargo test --test review_decisions -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /change-requests/{id}/decisions with decision = changes_requested and a note at the tip
```

```text
The decision is recorded with the tip sha and shown in the case file and history; landing at that tip is refused naming the changes-requested; a new tip stales it
```

```text
Request-changes without a note is accepted, the author's self-approval counts, or landing succeeds at a tip with unresolved changes-requested
```

##### Promises

P7

#### Prefactoring

None.

#### Records

None.

### S4

#### Targets

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

None.

src\/http\/handlers\/change\_requests\.rs

Extend

None.

README\.md

Extend

None.

tests\/review\_requests\.rs

#### Verification

```text
npm run types:check
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /change-requests/{id} with a pending review request and a stale approval
```

```text
The evidence area lists the reviewers with states, the stale approval is marked, and the Land button names each missing requirement
```

```text
The page hides the requested reviewers or shows Land as available while a blocker is missing
```

##### Promises

P8

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
