# Product brief: dashboard\-home

## Request

```text
## Outcome

`/` is a returning user's home — repositories, open change requests, and unread notifications first — and repository creation is a focused page instead of a seven-field form embedded in a feed.

## Why now

Plan decisions 2, 3 and R11 are still unshipped: the Dashboard renders a cross-repo journey feed and an inline create form that teaches the legacy `commands` field before the repository list. Review findings U-04, PM finding 2 and 6 all point here. The home screen is the first thing a GitHub/Entire user sees.

## Requirements

- Home (`/`): keep the shell; replace the body with:
  1. A clear heading and one primary "New repository" action (link to the new page). Empty state for a new user explains the three-step loop (open a change request, commit in the browser, land on passing evidence) and offers "New repository" / "Try a sample repository".
  2. Open change requests across readable repositories: title, repository, branch, state, latest check state, link. Empty state with next action.
  3. Repositories: name, description, open-change count, link. Empty state with next action.
  4. Unread notifications (most recent few): link to notifications, each item linked to its target when available (the notification issue adds the target; render a link if present now).
- Remove the cross-repo journey feed from the Dashboard. The event record moves to the repository History tab (separate issue). Remove the journey prop from the handler.
- New repository page: route `GET /repositories/new`, reachable from the Dashboard button, palette, and empty states. Form:
  - Create: name, description (optional), and an optional checkbox "Add a starter CI workflow" (default on) that seeds `.kiln/workflows/ci.toml` with a clear, editable starter job (a harmless shell step is fine). No legacy per-line `commands` field and no inline mirror fields.
  - Import: a second tab/section "Import from an existing URL" (public URL; private credentials are a separate issue) preserving current import behaviour and cleanup.
  - Server keeps accepting the create request with the same or updated fields; the UI must no longer send or advertise `commands` or mirror fields. Existing repositories with stored `commands` keep working internally until the legacy fallback is retired.
- Repository creation still seeds a first commit (README + optional starter workflow) and cleans up on failure. Validate name uniqueness/format and surface errors inline.
- Update the command palette destination for "create a repository" and any "New repository" links.
- Tests: Dashboard props/order no longer include journey; new page renders and creates a seeded repo; import path still works through the new page; failure cleanup; update the browser E2E to create from the new page.

## Acceptance criteria

- [ ] Dashboard shows open changes, repositories, unread notifications; no journey feed; repository list is above the fold on a normal desktop viewport.
- [ ] `/repositories/new` exists with Create and Import, no mirror/commands fields; seeds README + optional starter workflow; cleanup on failure.
- [ ] All links/empties/palette point to the new flow.
- [ ] Feature tests and E2E pass.

## Out of scope

Repository settings/edit/delete/mirror configuration (separate issue), sample repository generation (separate issue), remote import credentials (separate issue).

## Dependencies

Recommended after `#2` (interface system). The onboarding sample repo builds on this page.
```

## Work

M

```text
A returning user lands on a home that shows their repositories, open changes and unread notifications, and creates or imports a repository from a focused /repositories/new page
```

### Rework

None.

## Promises

### P1

Outcome

```text
A signed-in user creates a repository from the dedicated /repositories/new page — name, optional description, and an optional "Add a starter CI workflow" checkbox (default on) that seeds .kiln/workflows/ci.toml with a clear editable starter job — or imports an existing public URL, with no legacy per-line commands field in the UI; creation seeds a first commit (README + optional starter workflow), validates the name, surfaces errors inline, and cleans up on failure.
```

#### Amendment

None.

### P2

Outcome

```text
The dashboard home (/) keeps its shell and shows, in order: a heading with one primary "New repository" action plus an empty state explaining the three-step loop; open change requests across readable repositories with title, repository, branch, state, latest check state and a link; repositories with name, description, open-change count and a link; and the most recent unread notifications, each linked to its target when one exists. The cross-repo journey feed and its prop are gone.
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
GET /repositories/new renders a focused page with Create (name, optional description, starter-CI checkbox default on) and Import sections, no commands/mirror advertised for create; POST /repositories accepts the create without commands, seeds README + optional starter .kiln/workflows/ci.toml, cleans up on failure; import path and failure cleanup still work; palette and links point to /repositories/new
```

#### Promises

P1

#### Depends on

None.

#### Slice work

None.

### S2

```text
GET / renders heading + primary New repository action, empty state with the three-step loop, open change requests with latest check state, repositories with open-change counts, unread notifications with target links, and no journey feed or journey prop
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.
