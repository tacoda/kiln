# Acceptance brief: issue\-9\-any\-branch

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
A change request can be opened from a chosen base branch into a new or an existing head branch; a second open request on the same head branch is refused with a link to the existing request; the base branch must exist and differ from the head branch.
```

```text
No expectation yet covers the refusal shown when the chosen head branch is already checked out in another worktree, or what the duplicate-refusal link leads to.
```

yes

None.

None.

#### E2

##### Promises

P2

```text
Landing a change request fast-forwards the chosen base branch onto the head tip under the same compare-and-swap and evidence gate, removes the worktree, and keeps the head branch; closing a request also keeps the branch, so branch lifetime is independent of change-request lifetime.
```

```text
No expectation yet pins the user-visible outcome when the evidence gate fails mid-landing or the base moved (rebase message must name the base branch).
```

yes

None.

None.

#### E3

##### Promises

P3

```text
Pushes to any branch start the workflows that select that branch, and only the pushed branches; a request's own workflows start for the head branch of any open request, whatever the branch is named; a manual run can be aimed at a chosen branch; the default branch still refuses direct pushes.
```

```text
No expectation yet covers duplicate-run suppression when one push matches both a branch-selected workflow and a request workflow at the same commit, or whether scheduled runs stay on the default branch.
```

yes

None.

None.

#### E4

##### Promises

P4

```text
All trunk-based wording is gone from the product's documentation, site copy, UI text and comments; the product speaks of the default branch, the base branch and the head branch.
```

```text
No expectation yet covers a sweep for stray 'trunk' mentions beyond the surfaces a user reads, such as generated pages, historical entries and error messages.
```

yes

None.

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
Read public README.md: a change request 'cuts a branch from the chosen base branch (the default branch by default)' with an attached worktree; 'Landing fast-forwards the base branch onto the exact commit that passed, and the head branch stays visible for reuse'; a CR lands only when its latest firing passed and any declared review is satisfied, and 'a landing refuses with its reason when the passing firing is stale or the review isn't satisfied'; workflows fire on pushes, change requests, schedules, or by hand with typed inputs; git smart-HTTP endpoints need a token, pushing needs write access.
```

```text
Read public docs/plan.md: 'Any-branch development (supersedes the earlier trunk-only model; issue #9). Change requests base on any existing branch — the default branch by default — and use a new change/N head cut from the base or an existing branch as the head. Landing fast-forwards the chosen base and keeps the head branch; branches are ordinary visible work-in-progress. The default branch stays protected from direct pushes.' CI section: 'pushes to any branch, change branches, worktree commits alike' fire checks; nothing merges without a passing firing.
```

```text
Probe 'kiln route:list' (full, plus --path=change-requests and --path=workflow-runs filters): POST /repositories/{repository}/change-requests (change_requests::store), POST /repositories/{repository}/branch-change-requests (branches::store_change_request), POST /change-requests/{change_request}/lands, POST /change-requests/{change_request}/closes, POST /change-requests/{change_request}/rebases, POST /repositories/{repository}/workflow-runs (workflow_runs::store, manual run), GET|HEAD + POST /git/{repository}/{*path} (smart HTTP info_refs/service for push and fetch).
```

### E2

met

#### Observations

```text
Read public README.md: a change request 'cuts a branch from the chosen base branch (the default branch by default)' with an attached worktree; 'Landing fast-forwards the base branch onto the exact commit that passed, and the head branch stays visible for reuse'; a CR lands only when its latest firing passed and any declared review is satisfied, and 'a landing refuses with its reason when the passing firing is stale or the review isn't satisfied'; workflows fire on pushes, change requests, schedules, or by hand with typed inputs; git smart-HTTP endpoints need a token, pushing needs write access.
```

```text
Read public docs/plan.md: 'Any-branch development (supersedes the earlier trunk-only model; issue #9). Change requests base on any existing branch — the default branch by default — and use a new change/N head cut from the base or an existing branch as the head. Landing fast-forwards the chosen base and keeps the head branch; branches are ordinary visible work-in-progress. The default branch stays protected from direct pushes.' CI section: 'pushes to any branch, change branches, worktree commits alike' fire checks; nothing merges without a passing firing.
```

```text
Probe 'kiln route:list' (full, plus --path=change-requests and --path=workflow-runs filters): POST /repositories/{repository}/change-requests (change_requests::store), POST /repositories/{repository}/branch-change-requests (branches::store_change_request), POST /change-requests/{change_request}/lands, POST /change-requests/{change_request}/closes, POST /change-requests/{change_request}/rebases, POST /repositories/{repository}/workflow-runs (workflow_runs::store, manual run), GET|HEAD + POST /git/{repository}/{*path} (smart HTTP info_refs/service for push and fetch).
```

### E3

met

#### Observations

```text
Read public README.md: a change request 'cuts a branch from the chosen base branch (the default branch by default)' with an attached worktree; 'Landing fast-forwards the base branch onto the exact commit that passed, and the head branch stays visible for reuse'; a CR lands only when its latest firing passed and any declared review is satisfied, and 'a landing refuses with its reason when the passing firing is stale or the review isn't satisfied'; workflows fire on pushes, change requests, schedules, or by hand with typed inputs; git smart-HTTP endpoints need a token, pushing needs write access.
```

```text
Read public docs/plan.md: 'Any-branch development (supersedes the earlier trunk-only model; issue #9). Change requests base on any existing branch — the default branch by default — and use a new change/N head cut from the base or an existing branch as the head. Landing fast-forwards the chosen base and keeps the head branch; branches are ordinary visible work-in-progress. The default branch stays protected from direct pushes.' CI section: 'pushes to any branch, change branches, worktree commits alike' fire checks; nothing merges without a passing firing.
```

```text
Probe 'kiln route:list' (full, plus --path=change-requests and --path=workflow-runs filters): POST /repositories/{repository}/change-requests (change_requests::store), POST /repositories/{repository}/branch-change-requests (branches::store_change_request), POST /change-requests/{change_request}/lands, POST /change-requests/{change_request}/closes, POST /change-requests/{change_request}/rebases, POST /repositories/{repository}/workflow-runs (workflow_runs::store, manual run), GET|HEAD + POST /git/{repository}/{*path} (smart HTTP info_refs/service for push and fetch).
```

```text
Probe 'kiln schedule:list': scheduled tasks include fire-due-workflows every minute, workflow:recover every 5 minutes, workflow:prune and prune-old-builds daily, sync-due-mirrors every 15 minutes.
```

### E4

unmet

#### Observations

```text
Sweep of the public projection for trunk-based wording (grep -rni trunk over workspace public/): docs/plan.md:67 contains 'supersedes the earlier trunk-only model; issue #9'; docs/review.md lines 18, 19, 53, 63 contain 'trunk push', 'fast-forwarded the trunk', 'the trunk commit' (historical Dec 4 review walk); README.md, docs/feature/branches/brief.md and acceptance.md contain no 'trunk'. docs/plan.md is a surface P4 explicitly names for copy removal.
```

```text
Read public docs/plan.md: 'Any-branch development (supersedes the earlier trunk-only model; issue #9). Change requests base on any existing branch — the default branch by default — and use a new change/N head cut from the base or an existing branch as the head. Landing fast-forwards the chosen base and keeps the head branch; branches are ordinary visible work-in-progress. The default branch stays protected from direct pushes.' CI section: 'pushes to any branch, change branches, worktree commits alike' fire checks; nothing merges without a passing firing.
```

product_violation

#### Waiver

None.
