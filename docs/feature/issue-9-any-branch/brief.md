# Product brief: issue\-9\-any\-branch

## Request

```text
## Outcome

Drop the trunk-only model. A change request can start from and land into a chosen base branch, can use a new or an existing head branch, and leaves the branch in place after landing; pushes and manual runs work on any branch. The default branch stays protected, but other branches are ordinary visible work-in-progress.

## Why now

The product is pivoting away from the locked trunk-based doctrine: branches should stay visible so in-progress work reads like a GitHub PR branch or an Entire trail. Today `open_change_request` always bases on the default branch and names the branch `change/{number}`; `trigger_fires` assumes `change/` prefixes; `AfterPush` only starts runs for the default branch and open CR branches; manual runs always use the default branch; landing always deletes the head branch; UI/README copy says "trunk-based". This is the model change.

## Requirements

- **Change requests choose base and head**:
  - Opening a change request (from the repo Changes tab, a branch page, an issue, or API when present) lets a write member pick the base branch (existing branches; default = repository default branch) and choose: create a new head branch from the base (default naming `change/{number}`), or use an existing branch as the head. At most one open change request per head branch; refuse duplicates with a link to the existing CR. Validate base exists and base != head.
  - Attach the worktree to the chosen head branch and keep the existing atomic cleanup on failure. Handle a branch already checked out in another worktree with a clear refusal.
  - From a branch page, "Open change request" prefills head (that branch) and base (default branch).
  - Rebase, diff, impact/plan and commit lists already use `base_branch`; update copy and error messages from "trunk" to "base branch"/"default branch".
- **Landing and branch lifetime**:
  - Landing fast-forwards the chosen base branch onto the head tip with the same compare-and-swap and evidence gate (latest passing firing at tip, review policy). Works for non-default base branches.
  - Landing removes the worktree but **keeps the head branch** by default; the change request becomes merged with its merge commit, and the branch remains visible with a link to the merged CR. The branch can be reused for a new change request later. Deleting a branch is an explicit action from the Branches surface (`#8`).
  - Closing a CR also keeps the branch; deleting is separate.
  - Landing into a base that moved requires a rebase, as today; message names the base branch.
- **Runs work on any branch**:
  - Thread the pushed branch/ref updates from the git receive-pack handler into `AfterPush`; push any branch and `on.push` workflows whose `branches` filter matches fire for that branch (and only the pushed branches, not unrelated ones). No duplicate runs at the same sha (existing guard).
  - `change_request` workflow triggers fire for an open change request's head branch regardless of branch name (remove the `change/` prefix assumption) when the branch is pushed or its worktree commits; `on.push` and `change_request` triggers can both match as declared.
  - Manual runs can target a chosen branch (selector in the Run form, defaulting to the default branch): validate the branch, parse the workflow from that branch, use its head sha, enforce write permission. Schedules keep firing on the default branch. Deploy gates/policies stay as they are unless noted; document that deploy jobs run from the default branch.
  - Default branch protection stays: direct push/force-push to the default branch is refused; other branches accept direct pushes from write members (normal git behaviour). Per-branch protection configuration is out of scope.
- **Copy/docs**: remove "trunk-based" from README, site copy, `docs/plan.md` (record the decision that supersedes it), UI error text and comments where it states policy; use "default branch"/"base branch"/"head branch". Do not expose "trunk" in new UI copy (`#4` vocabulary).
- Tests: open CR with new branch on non-default base; open CR with existing head branch; duplicate head refusal; land into a non-default base keeps the branch and removes worktree; rebase against non-default base; push to arbitrary branch fires push workflow only for matching branches; non-`change/` CR branch fires change_request workflow; manual run on a branch; direct default-branch push still refused; existing core-loop and landing tests updated.

## Acceptance criteria

- [ ] Change requests pick base/head branches, support existing branches, and enforce one open CR per head branch.
- [ ] Landing targets the chosen base and preserves the head branch by default; branch lifetime is independent of CR lifetime.
- [ ] Push triggers and manual runs work on non-default branches; default branch stays protected.
- [ ] "Trunk-based" doctrine/copy is removed from docs/site/UI; vocabulary is consistent.
- [ ] Tests and E2E pass.

## Out of scope

Branch protection rules UI, merge commits (fast-forward landing stays), retargeting a base after opening, tags/releases, cross-repo branches.

## Dependencies

Recommended after `#8` (branch surface) and coordinates with `#19`/`#20` (workflow editing/manual run UI), `#21` (agent work base branch), and `#13` (history events).
```

## Work

L

```text
Change requests and runs work on any branch (retire the trunk-only model)
```

### Rework

None.

## Promises

### P1

Outcome

```text
A change request can start from and land into a chosen base branch and use a new or an existing head branch; at most one open request per head branch, duplicates refused with a link to the existing CR; base must exist and differ from head.
```

#### Amendment

None.

### P2

Outcome

```text
Landing fast-forwards the chosen base branch onto the head tip with the same compare-and-swap and evidence gate, removes the worktree, and keeps the head branch; closing a CR also keeps the branch. Branch lifetime is independent of CR lifetime.
```

#### Amendment

None.

### P3

Outcome

```text
Push triggers fire on any pushed branch (on.push branches filter matches only the pushed branches) and change_request triggers fire for any open CR head branch; manual runs can target a chosen branch; the default branch stays protected from direct pushes.
```

#### Amendment

None.

### P4

Outcome

```text
Trunk-based doctrine and copy are removed from README, site copy, docs/plan.md, UI text and comments; vocabulary uses default branch / base branch / head branch.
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
Open a change request on a chosen base branch with a new (change/{n}) or existing head branch; duplicate head refused
```

#### Promises

P1

#### Depends on

None.

#### Slice work

None.

### S2

```text
Land into the chosen base branch, keep the head branch, remove the worktree; closing keeps the branch
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.

### S3

```text
Runs fire on any pushed branch and for any open CR head branch; manual runs target a chosen branch; default branch stays protected
```

#### Promises

P3

#### Depends on

None.

#### Slice work

None.

### S4

```text
Remove trunk-based copy from README, site copy, docs/plan.md and UI
```

#### Promises

P4

#### Depends on

None.

#### Slice work

None.

### S5

```text
Tests cover base/head selection, landing keeps branch, arbitrary-branch push, non-change/ CR branch, manual run on a branch, default push refused
```

#### Promises

P1

P2

P3

#### Depends on

None.

#### Slice work

None.
