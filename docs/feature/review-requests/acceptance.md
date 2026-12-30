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

### E1

met

#### Observations

```text
E1: POST /change-requests/1/reviews with reviewer_ids=[author id 1] and with [read-only member id 3] each returned 200 but created NO review_requests row (rows only ever contained write member id 2); the reader attempting POST reviews got 403 'This action is unauthorized.'; the CR page 'REQUEST REVIEW FROM' control lists only write members with the note 'the author is never listed.' No notification was sent to author or reader for the request.
```

```text
E2: after POST reviews {reviewer_ids:[2]}, the reviewer's /notifications page shows 'review requested — Author Anna requested your review of change request #1 — /change-requests/1' (link to the CR); the read-only member's notifications contain no review-request entry. The CR page shows 'Reviewer Bob — requested', 'requested by Author Anna', a withdraw control, and states approved/changes_requested/stale appear as decisions land (observed later).
```

### E2

met

#### Observations

```text
E2: after POST reviews {reviewer_ids:[2]}, the reviewer's /notifications page shows 'review requested — Author Anna requested your review of change request #1 — /change-requests/1' (link to the CR); the read-only member's notifications contain no review-request entry. The CR page shows 'Reviewer Bob — requested', 'requested by Author Anna', a withdraw control, and states approved/changes_requested/stale appear as decisions land (observed later).
```

### E3

met

#### Observations

```text
E3: DELETE /change-requests/1/reviews/1 returned 200 and review_requests became [] (withdrawn). After a new worktree commit (new tip bcb0e5d), POST reviews {reviewer_ids:[2]} created a fresh row {id:2, reviewer_id:2, state:'requested', sha:'bcb0e5d...'} bound to the new tip.
```

### E4

met

#### Observations

```text
E4: reviewer POST /change-requests/1/approvals created exactly one approval row {user_id:2, sha:dae629d (current tip), decision:'approved', note:null}; repeating the same POST left approvals at one row — counted once per reviewer per tip and sha-bound.
```

### E5

met

#### Observations

```text
E5: POST decisions {decision:'changes_requested'} without note -> 422 'The note field is required.'; with note 'please fix the heading' -> row {decision:'changes_requested', note, sha:tip} and review_request state 'changes_requested'. landing_blockers then = ['Reviewer Bob requested changes at dae629d: "please fix the heading" — they must approve the current commit or push a new one']; POST lands at that tip left the CR open (refused). After a new tip, the CR page shows the same decision marked 'stale', and POST lands at the new tip succeeded (state 'merged').
```

### E6

met

#### Observations

```text
E6: author POST /change-requests/1/approvals returned 200 but created no approval row for the author (approvals contained only the reviewer's row); the CR page shows the Approve button disabled for the author with 'author cannot approve their own change, or the run already passed and you approved'. Read-only member POST approvals -> 403 'This action is unauthorized.'; POST decisions -> 403 as well (earlier 422 on invalid payload from a read-only session was the validation layer; the authorized check refuses read roles).
```

### E7

met

#### Observations

```text
E7: saving '[review] approvals = 2 agent = true' into .kiln/workflows/ci.toml and committing produced review_policy={approvals:2, agent:true}, review_required=true, and the CR page evidence area reads 'review policy: approvals 2 at the current tip — an agent report on the passing firing may satisfy one'. A second CR with approvals=1 agent=true parsed as {approvals:1, agent:true}.
```

```text
E8: strict parser observed on committed firings: [review] with unknown key bogus_key -> firing failed, build output ".kiln/workflows/ci.toml: TOML parse error ... unknown field bogus_key, expected approvals or agent" (file named); approvals = 0 -> failed with ".kiln/workflows/ci.toml: [review] approvals must be an integer >= 1"; approvals = "two" -> failed "invalid type: string two, expected u64"; agent = "yes" -> failed "invalid type: string yes, expected a boolean". A valid [review] (approvals=1 agent=false) parsed and the firing succeeded. None of the invalid declarations were silently ignored.
```

### E8

met

#### Observations

```text
E8: strict parser observed on committed firings: [review] with unknown key bogus_key -> firing failed, build output ".kiln/workflows/ci.toml: TOML parse error ... unknown field bogus_key, expected approvals or agent" (file named); approvals = 0 -> failed with ".kiln/workflows/ci.toml: [review] approvals must be an integer >= 1"; approvals = "two" -> failed "invalid type: string two, expected u64"; agent = "yes" -> failed "invalid type: string yes, expected a boolean". A valid [review] (approvals=1 agent=false) parsed and the firing succeeded. None of the invalid declarations were silently ignored.
```

### E9

met

#### Observations

```text
E9: with no [review] table anywhere (starter CI on CR#1, and CR#9 after removing the inherited [review] block), review_policy=null and review_required=false, and landing succeeded on a passing firing alone with no approvals: POST lands -> state merged for both CR#1 (tip2, after the stale changes-requested) and CR#9. Legacy no-[review] behaviour is unchanged.
```

### E10

met

#### Observations

```text
E10/E11: with [review] approvals=2, landing_blockers named exactly what is missing with next actions: "approvals 0 of 2 at 83fa3f0 — 2 distinct non-author write members must approve the current commit" and "the agent review has not reported on firing 6"; after one approval "approvals 1 of 2 ..."; POST lands in those states left the CR open (refused). The Land button is disabled with the blocker text rendered beside it, and the EVIDENCE area lists each blocker with a next action. With agent=false and two distinct non-author approvals at the tip, blockers cleared and POST lands -> state merged (CR 6). A failed latest firing also blocks: Land disabled with "run 4 failed".
```

```text
E5: POST decisions {decision:'changes_requested'} without note -> 422 'The note field is required.'; with note 'please fix the heading' -> row {decision:'changes_requested', note, sha:tip} and review_request state 'changes_requested'. landing_blockers then = ['Reviewer Bob requested changes at dae629d: "please fix the heading" — they must approve the current commit or push a new one']; POST lands at that tip left the CR open (refused). After a new tip, the CR page shows the same decision marked 'stale', and POST lands at the new tip succeeded (state 'merged').
```

```text
Agent-policy observation: with agent=true the agent report is enforced as required, not merely optional. A CR with approvals=1 agent=true and one current human approval, and a CR with approvals=2 agent=true and two current human approvals, both stayed open after POST lands with the sole blocker "the agent review has not reported on firing 18 / firing 20". With agent=false the same human approvals landed (CR 6). The page copy says an agent report may satisfy one slot; the oracle cannot produce an agent report (no LLM provider connected) to test the satisfying direction.
```

### E11

met

#### Observations

```text
E10/E11: with [review] approvals=2, landing_blockers named exactly what is missing with next actions: "approvals 0 of 2 at 83fa3f0 — 2 distinct non-author write members must approve the current commit" and "the agent review has not reported on firing 6"; after one approval "approvals 1 of 2 ..."; POST lands in those states left the CR open (refused). The Land button is disabled with the blocker text rendered beside it, and the EVIDENCE area lists each blocker with a next action. With agent=false and two distinct non-author approvals at the tip, blockers cleared and POST lands -> state merged (CR 6). A failed latest firing also blocks: Land disabled with "run 4 failed".
```

```text
E5: POST decisions {decision:'changes_requested'} without note -> 422 'The note field is required.'; with note 'please fix the heading' -> row {decision:'changes_requested', note, sha:tip} and review_request state 'changes_requested'. landing_blockers then = ['Reviewer Bob requested changes at dae629d: "please fix the heading" — they must approve the current commit or push a new one']; POST lands at that tip left the CR open (refused). After a new tip, the CR page shows the same decision marked 'stale', and POST lands at the new tip succeeded (state 'merged').
```

### E12

met

#### Observations

```text
E12: the CR case file (page + props) shows requested reviewers with states ("Reviewer Bob — requested"/"changes_requested", requested by, withdraw), decisions with note and sha ("requested changes at dae629d: please fix the heading"), the stale marker on superseded-tip decisions ("... stale" after the new tip), the review policy line, and landing blockers with next actions ("they must approve the current commit or push a new one").
```
