# Acceptance brief: review\-requests

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

P6

```text
A change request can be sent for review only to named members with write capability, and never to the author of the change request.
```

```text
The oracle does not see the exact refusal wording when the author or a non-write-capable member is named; it sees only that the request is refused.
```

yes

yes

None.

#### E2

##### Promises

P1

P6

```text
Each named reviewer is notified with a link to the change request, and the change request shows each reviewer with a state: requested, approved, changes requested, or stale.
```

```text
The oracle does not see the notification channel or delivery timing beyond the link being sent, nor how each state is visually marked.
```

yes

yes

None.

#### E3

##### Promises

P1

P6

```text
A review request can be re-sent after a new tip arrives, and an outstanding request can be withdrawn.
```

```text
The oracle does not see what happens to decisions already recorded at an older tip when a request is re-sent or withdrawn.
```

yes

no

None.

#### E4

##### Promises

P2

P7

```text
A reviewer can approve on the current tip; the approval counts once per reviewer per tip and is bound to that exact tip.
```

```text
The oracle does not see how a repeated approval at the same tip is presented to the reviewer beyond not counting a second time.
```

yes

yes

None.

#### E5

##### Promises

P2

P7

```text
Requesting changes requires a note; it blocks landing at that tip until the reviewer resolves it or a new tip arrives.
```

```text
The oracle does not see the exact wording of the landing block beyond that the unresolved changes-requested is named.
```

yes

no

None.

#### E6

##### Promises

P2

P7

```text
The author can never approve their own change request, and members with only read access can never record a review decision.
```

```text
The oracle does not see the exact refusal responses for a self-approval attempt or a read-only attempt beyond that both are refused.
```

yes

yes

None.

#### E7

##### Promises

P3

P5

```text
A workflow TOML file can declare an explicit [review] policy: approvals = N with N at least 1, meaning that many distinct non-author human approvals at the current tip, and agent = true or false for whether an agent report on the passing firing may satisfy one approval.
```

```text
The oracle does not see what an agent report must contain to satisfy a slot, nor how multiple workflow files declaring [review] are combined.
```

yes

yes

None.

#### E8

##### Promises

P3

P5

```text
The [review] policy parser rejects unknown keys and invalid values instead of silently ignoring them.
```

```text
The oracle does not see the exact parse error text beyond that an invalid declaration is rejected.
```

yes

yes

None.

#### E9

##### Promises

P3

P5

```text
When no workflow file declares a [review] policy, the legacy kiln/agent declared-review behaviour is preserved unchanged.
```

```text
The oracle does not see the internals of the legacy behaviour; it sees only that outcomes are unchanged when no [review] table is declared.
```

yes

yes

None.

#### E10

##### Promises

P4

P8

```text
Landing enforces the review policy authoritatively: a latest passing firing at the tip, the required approvals current at that tip, no unresolved changes-requested at that tip, and the agent policy.
```

```text
The oracle does not see enforcement of non-review landing requirements beyond the passing firing, only the review requirements named in the promise.
```

yes

no

None.

#### E11

##### Promises

P4

P8

```text
The Land action and the inline refusal on the change request page name the exact missing requirements and the next actions to satisfy them.
```

```text
The oracle does not see the exact message layout or link targets beyond each missing requirement and next action being named.
```

yes

no

None.

#### E12

##### Promises

P4

P8

```text
The change request case file shows the requested reviewers, their decisions, the notes, and staleness.
```

```text
The oracle does not see decisions recorded at superseded tips beyond their staleness being shown.
```

yes

yes

None.

### Waivers

None.

## Charter

None.

## Examination

None.
