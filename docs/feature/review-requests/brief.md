# Product brief: review\-requests

## Request

```text
GitHub issue tacoda/kiln#15 — Review requests and review decisions on exact evidence. A change request can be sent to named reviewers; each reviewer can approve or request changes with a note at the current tip; landing reads explicit, current review evidence and explains any missing requirement. Nobody can merge work with stale or self-approval. Requirements: (1) explicit [review] table in workflow TOML (approvals = N >= 1 non-author human approvals at current tip, agent = true|false) — strict parser, documented; absent table preserves current behaviour (kiln/agent step anywhere implies declared review satisfied by agent report or one human approval); present table is authoritative; landing enforces latest passing firing at tip + required current approvals + no unresolved request-changes at tip + agent policy. (2) request review on an open CR from write members to one or more write-capable members (not the author); reviewers recorded, notified with a link, displayed with state (requested/approved/changes requested/stale); re-request after new commits; withdraw/cancel. (3) decisions from the CR page: approve (counted, one per reviewer per tip, new tip makes stale), request-changes (requires note, recorded with sha, blocks landing at that tip, resolved by reviewer or new tip); author cannot self-approve; read role cannot decide; server enforces. (4) Land action shows exact missing requirements as text with links/next actions; landing refusal inline on the CR page. (5) case file shows requested reviewers, approvals, changes-requested notes, staleness, review requirement. Tests: notifications to named reviewers only, approve counts, changes-requested blocks, new commit stales decisions, self-review blocked, required count 2 needs two distinct non-author approvals, explicit policy vs legacy fallback, landing refusal messages, read/write permissions.
```

## Work

L

```text
Explicit, evidence-bound review on every change request: named reviewers, sha-bound decisions, and a landing that names exactly what is missing
```

### Rework

None.

## Promises

### P1

Outcome

```text
A change request can be sent to named write-capable reviewers (never the author); they are notified with a link and shown with state: requested, approved, changes requested, stale; requests can be re-sent after a new tip and withdrawn
```

#### Amendment

None.

### P2

Outcome

```text
Reviewers decide on the current tip: approve counts once per reviewer per tip and is sha-bound, request-changes requires a note and blocks landing at that tip until the reviewer resolves it or a new tip arrives; the author can never self-approve and read roles cannot decide
```

#### Amendment

None.

### P3

Outcome

```text
Workflow TOML can declare an explicit [review] policy — approvals = N (>=1) distinct non-author human approvals at the current tip and agent = true|false for whether an agent report on the passing firing may satisfy one approval; the strict parser rejects unknown keys and bad values, and when no file declares it the legacy kiln/agent declared-review behaviour is preserved unchanged
```

#### Amendment

None.

### P4

Outcome

```text
Landing enforces the policy authoritatively — latest passing firing at tip, required approvals current at tip, no unresolved changes-requested at tip, agent policy — and the Land action plus inline refusal name the exact missing requirements with next actions; the case file shows reviewers, decisions, notes and staleness
```

#### Amendment

None.

### P5

Outcome

```text
P3
```

#### Amendment

None.

### P6

Outcome

```text
P1
```

#### Amendment

None.

### P7

Outcome

```text
P2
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

### S1

```text
A workflow file declares [review] with approvals = N and agent = true|false; the strict parser validates it and landing enforces it authoritatively (legacy kiln/agent fallback preserved when absent)
```

#### Promises

P5

#### Depends on

None.

#### Slice work

None.

### S2

```text
A write member requests review from named write-capable members (never the author); requests are recorded, the named reviewers are notified with a link, and the page shows each reviewer's state (requested, approved, changes requested, stale); re-request after a new tip, withdraw/cancel
```

#### Promises

P6

#### Depends on

None.

#### Slice work

None.

### S3

```text
Reviewers record sha-bound decisions at the current tip: approve (counted once per reviewer per tip) and request-changes (requires a note, blocks landing at that tip until resolved by the reviewer or a new tip); the author cannot self-approve and read roles cannot decide
```

#### Promises

P7

#### Depends on

None.

#### Slice work

None.

### S4

```text
The change request page shows the review policy, requested reviewers with states, decisions with notes and staleness, and the exact landing blockers as text with next actions
```

#### Promises

P8

#### Depends on

None.

#### Slice work

None.
