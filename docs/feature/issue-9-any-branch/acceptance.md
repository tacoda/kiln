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

None.
