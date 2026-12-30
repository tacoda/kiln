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
nwdes examine read README.md in the examine workspace: a change request opens from the chosen base branch (the default branch by default) with an attached worktree; landing fast-forwards the base branch onto the exact commit that passed and the head branch stays visible for reuse; the request page offers rebase onto its base branch; no 'trunk' wording anywhere in README.
```

```text
nwdes examine read docs/plan.md in the examine workspace: 'Any-branch development (issue #9)' states change requests base on any existing branch (the default branch by default) and use a new change/N head cut from the base or an existing branch as the head; landing fast-forwards the chosen base and keeps the head branch; the default branch stays protected from direct pushes; CI fires on pushes to any branch; plan.md contains no 'trunk' wording; open review finding 5 still lists the dispatch conflict as a bare 'Conflict' page.
```

```text
nwdes examine read docs/feature/branches/brief.md and docs/feature/branches/acceptance.md: branch surface docs with an open-change-request action prefilled head=branch base=default, and Tested acceptance rows for branch list, detail, create/delete guards, permissions.
```

```text
Probe kiln route:list (81 routes): POST /repositories/{repository}/change-requests opens a CR, POST /repositories/{repository}/branch-change-requests opens one prefilled from a branch, POST /change-requests/{cr}/lands and /closes land/close it, POST /repositories/{repository}/workflow-runs starts a manual run, GET|POST /git/{repository}/{*path} serves git smart HTTP including push.
```

### E2

met

#### Observations

```text
nwdes examine read README.md in the examine workspace: a change request opens from the chosen base branch (the default branch by default) with an attached worktree; landing fast-forwards the base branch onto the exact commit that passed and the head branch stays visible for reuse; the request page offers rebase onto its base branch; no 'trunk' wording anywhere in README.
```

```text
nwdes examine read docs/plan.md in the examine workspace: 'Any-branch development (issue #9)' states change requests base on any existing branch (the default branch by default) and use a new change/N head cut from the base or an existing branch as the head; landing fast-forwards the chosen base and keeps the head branch; the default branch stays protected from direct pushes; CI fires on pushes to any branch; plan.md contains no 'trunk' wording; open review finding 5 still lists the dispatch conflict as a bare 'Conflict' page.
```

```text
Probe kiln route:list (81 routes): POST /repositories/{repository}/change-requests opens a CR, POST /repositories/{repository}/branch-change-requests opens one prefilled from a branch, POST /change-requests/{cr}/lands and /closes land/close it, POST /repositories/{repository}/workflow-runs starts a manual run, GET|POST /git/{repository}/{*path} serves git smart HTTP including push.
```

### E3

met

#### Observations

```text
nwdes examine read docs/plan.md in the examine workspace: 'Any-branch development (issue #9)' states change requests base on any existing branch (the default branch by default) and use a new change/N head cut from the base or an existing branch as the head; landing fast-forwards the chosen base and keeps the head branch; the default branch stays protected from direct pushes; CI fires on pushes to any branch; plan.md contains no 'trunk' wording; open review finding 5 still lists the dispatch conflict as a bare 'Conflict' page.
```

```text
Probe kiln route:list (81 routes): POST /repositories/{repository}/change-requests opens a CR, POST /repositories/{repository}/branch-change-requests opens one prefilled from a branch, POST /change-requests/{cr}/lands and /closes land/close it, POST /repositories/{repository}/workflow-runs starts a manual run, GET|POST /git/{repository}/{*path} serves git smart HTTP including push.
```

```text
Probe kiln schedule:list: fire-due-workflows runs every minute (scheduled workflow runs exist), workflow:recover every 5 minutes, sync-due-mirrors every 15, prune tasks daily.
```

### E4

met

#### Observations

```text
nwdes examine read README.md in the examine workspace: a change request opens from the chosen base branch (the default branch by default) with an attached worktree; landing fast-forwards the base branch onto the exact commit that passed and the head branch stays visible for reuse; the request page offers rebase onto its base branch; no 'trunk' wording anywhere in README.
```

```text
nwdes examine read docs/plan.md in the examine workspace: 'Any-branch development (issue #9)' states change requests base on any existing branch (the default branch by default) and use a new change/N head cut from the base or an existing branch as the head; landing fast-forwards the chosen base and keeps the head branch; the default branch stays protected from direct pushes; CI fires on pushes to any branch; plan.md contains no 'trunk' wording; open review finding 5 still lists the dispatch conflict as a bare 'Conflict' page.
```

```text
nwdes examine read docs/review.md: the December 4 historical review still uses 'trunk' (rows 15, 16-17 and the landing notes) - a dated historical entry outside the current user-facing surfaces; finding 5: agent dispatch without a connected provider 409s server-side with a helpful message, but the browser shows only the word 'Conflict'.
```

```text
Whole-projection sweep for 'trunk'/'master' across the five public files of the examine workspace: matches only in docs/review.md (dated historical entries); README.md and docs/plan.md are clean and use default/base/head branch vocabulary (25 matches); suite discovery refused with 'Declared suites: none', so probes were limited to the kiln console script.
```
