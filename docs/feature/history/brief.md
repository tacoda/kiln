# Product brief: history

## Request

```text
Repository History tab (issue tacoda/kiln#13): each repository gets a History tab — URL-backed, deep-linkable, paginated newest-first (50/page) — showing its event log: human label (shared label map), summary, actor (or 'system'), timestamp, and links to the change request / run / issue / agent session / deployment it concerns when applicable. Filters via query params: kind group (changes, runs, issues, agents, reviews, deploys, admin) and actor; clear filter; empty state. All significant actions write history events: repository settings/lifecycle, mirror changes/sync failures, member add/remove/role change, review request/decision/approval, secret/environment changes (names and counts only, never values), workflow pause/resume, deployment/rollback, agent filing, land — reuse record_journey/event model, add missing ones. Repo history link in the repository tabs; link event targets from run/build/change pages. No cross-repo journey feed on the Dashboard. Tests: pagination/filter/permissions; events for settings/member/secret/review actions; summaries never contain secret values; UI renders links.
```

## Work

L

```text
The forge holds all the information: one filterable record of every change and decision per repository
```

### Rework

None.

## Promises

### P1

Outcome

```text
Each repository's History tab (/repositories/{id}/history) is URL-backed and deep-linkable and renders its event log paginated newest-first, 50 per page, each row with human label, summary, actor (or 'system'), timestamp, and links to the change request / run / issue / agent session it concerns; permissions match repository view.
```

#### Amendment

None.

### P2

Outcome

```text
Repository settings/lifecycle, mirror changes and sync failures, member add/remove/role change, review decision/approval, secret/environment changes (names and counts only, never values), deployment, agent filing and land all write journey events; no secret value ever lands in a summary.
```

#### Amendment

None.

### P3

Scenario

```text
Filter and paginate the history
```

```text
the History tab is open
```

```text
the viewer filters by kind group or actor via query parameters, clears the filter, or moves between pages
```

```text
the URL carries the state, the rows match the filter, an empty state shows when nothing matches, and 50 events per page render newest-first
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
The repository page's tabs link to a History page that renders the repository's journey events newest-first, 50 per page, each row showing a human label, summary, actor or 'system', timestamp and links to its change request / run / issue / agent session; the page is URL-backed with kind-group and actor filters, a clear filter, an empty state and pagination, all via query parameters; viewers are exactly those who can view the repository
```

#### Promises

P1

P3

#### Depends on

None.

#### Slice work

None.

### S2

```text
Significant repo-scoped actions emit journey events: repository created, mirror added/changed/disabled and sync failures, member added/removed/role changed, environment (secret) added/updated/removed with names and counts only, issue opened/commented, review approval, deployment recorded, agent filing and land; summaries never contain secret values and issue targets link to the issue
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.
