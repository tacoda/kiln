# Product brief: branches

## Request

```text
GitHub issue tacoda/kiln#8: Branches are first-class — add a Branches surface to the repository page: list every refs/heads/* branch with default badge, head SHA+subject, author, date, ahead/behind vs default branch, latest run status, and CR links; a deep-linkable branch detail view (URL-encoded names incl. slashes) with commits not in the default branch, files at the head ref, diff vs default (reuse diff parser, handle missing merge base), runs, CRs, and checkout/fetch instructions; an action to open a CR prefilled with head=this branch, base=default; write-member create branch (git ref-rule validation, duplicate refusal, safe arg arrays, history event) and delete branch (refuse default, refuse open-CR head, unmerged-commits confirmation, worktree cleanup, lease/safe delete, history); read members see no mutation actions; empty-repo empty state; branch names always passed as args never shell-interpolated; missing branch handled gracefully. Tests with real git repos covering list data, detail, create validation/duplicate, delete guards, slash names, permissions, empty repo.
```

## Work

L

```text
In-progress work is visible and manageable as branches in the kiln UI
```

### Rework

None.

## Promises

### P1

Outcome

```text
The Branches tab lists every branch (default first) with head SHA and subject, author, date, commits ahead/behind the default branch, latest run status, and links to its change requests, with search when there are many
```

#### Amendment

None.

### P2

Outcome

```text
Each branch has a deep-linkable detail view (URL-encoded names with slashes) showing commits not in the default branch, files at the head ref, the diff against the default branch, runs, change requests, checkout/fetch instructions, and an open-change-request action prefilled head=branch base=default
```

#### Amendment

None.

### P3

Outcome

```text
Write members can create a branch from any branch or commit start point with git ref-rule validation and clear duplicate refusal, and can safely delete a branch: default refused, open-CR head refused, unmerged commits require explicit confirmation, attached worktree removed, delete uses a lease, and both record history
```

#### Amendment

None.

### P4

Outcome

```text
Read-only members see the branch list and detail with no create/delete/CR actions; empty repositories show an honest empty state; branch names with slashes round-trip through URLs; a branch deleted between list and click is refused cleanly; names are always passed as git arguments, never shell-interpolated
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
Branches tab lists every branch with default badge, head SHA+subject, author, date, ahead/behind, latest run, CR links, and search
```

#### Promises

P1

#### Depends on

None.

#### Slice work

M

```text
Branches surface is browsable on the repository page
```

##### Rework

None.

### S2

```text
Branch detail view deep-linked by URL-encoded name: commits not in default, files at head ref, diff vs default, runs, CRs, checkout instructions, open-CR prefill
```

#### Promises

P2

#### Depends on

S1

#### Slice work

M

```text
One branch is inspectable end to end
```

##### Rework

None.

### S3

```text
Write members create branches with git ref-rule validation and duplicate refusal, recording history
```

#### Promises

P3

#### Depends on

S1

#### Slice work

M

```text
A new branch exists from the UI
```

##### Rework

None.

### S4

```text
Write members delete branches safely: default and open-CR heads refused, unmerged commits need confirmation, worktree removed, lease delete, history recorded
```

#### Promises

P3

#### Depends on

S3

#### Slice work

M

```text
A branch can be removed without losing work silently
```

##### Rework

None.

### S5

```text
Read members see no mutation actions; empty repo, slash names, and deleted-between-list-and-click handled cleanly
```

#### Promises

P4

#### Depends on

S2

#### Slice work

S

```text
The surface is safe for every membership role
```

##### Rework

None.
