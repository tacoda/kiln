# Product brief: targeted\-notifications

## Request

```text
## Outcome

Notifications reach only the people party to the work, link to the exact item that needs them, and cannot drown the inbox — so a review request or waiting deploy is seen and routine activity is quiet.

## Why now

`notify_participants` currently notifies the owner and every member for every journey event, including firing start/pass; emails are sent inline during the request; the list is capped at 50 with no pagination or links; there is no unread badge in the shell. Review T-07 and plan R12 remain open.

## Requirements

- **Recipient scoping**: replace "all members" with a participant resolver. Notify only people party to the event, excluding the actor:
  - change request: author, commenters (CR/issue/diff), requested reviewers, approvers, agent dispatcher; new comment -> those participants.
  - review request/decision, approval, landing -> CR participants and relevant reviewers.
  - run failure/pass on a CR branch -> CR participants; on the default branch -> repository owner/admins responsible; manual/re-run -> triggerer plus owner.
  - waiting deploy/person gate -> members whose role can decide (write/admin as gate requires) or owner.
  - agent session finished/failed -> dispatcher, CR participants if attached; duty agent filing -> CR participants/owner.
  - new issue/comment -> issue author, commenters.
  - repository admin events (settings/member) -> owner/admins, not every reader.
  Add an explicit mapping in one place with tests proving an unrelated member receives nothing.
- **Links and unread state**: every notification links to its target (change request, run, issue, agent session, deployment, settings area); add target fields/derivation on the notification/journey record as needed. The shell shows an unread count that updates after reads; the list paginates (e.g., 25/page) with next/prev; clicking a notification opens the target and marks that notification read; "mark all read" stays explicit. Document the read semantics (do not silently mark everything read on page view unless chosen).
- **Preferences**: per-user notification categories in Settings/account (comments & reviews, run results, waiting approvals/deploys, agent sessions, repository/admin changes); default on for actionable items, off or low for routine; stored reliably (JSON column); preference respected at creation time and tested. 
- **Email**: queue notification mail on the queue instead of sending inline during the action; include target URL; a mail failure must not fail the action; document SMTP env configuration (and leave SMTP UI to ops/admin as appropriate). Respect preferences.
- **UI**: Dashboard notification section and Notifications page use links, unread styling, empty states, pagination, and the shared components.
- Tests: participant resolution for each category (actor excluded, unrelated member excluded), links, individual/all read, pagination, preference suppression, queued mail, admin settings events.

## Acceptance criteria

- [ ] Unrelated members receive no notifications; participants do; actor excluded.
- [ ] Every notification links to its target and read state updates honestly; badge and pagination work.
- [ ] Per-category preferences exist and are honoured; mail is queued and non-fatal.
- [ ] Tests and E2E pass.

## Out of scope

Digests, push/browser notifications, webhooks, mention parsing beyond obvious @mentions if not already supported.

## Dependencies

Coordinates with `#13` history events and `#15` review notifications; badge placement is in the shell (`#5`). Do `#2` components first.
```

## Work

L

```text
Notifications reach only the people party to the work, link to the exact item that needs them, respect per-user category preferences, and keep routine activity quiet — with queued, non-fatal mail and an honest unread badge.
```

### Rework

None.

## Promises

### P1

Outcome

```text
Recipient scoping: only people party to the event are notified (per-kind participant resolver), excluding the actor; unrelated members receive nothing.
```

#### Amendment

None.

### P2

Outcome

```text
Every notification links to its target (change request, run, issue, agent session, deployment, settings area); the shell shows an honest unread badge; the list paginates 25/page with next/prev; clicking a notification opens the target and marks it read; mark-all-read stays explicit and viewing the list does not silently mark read.
```

#### Amendment

None.

### P3

Outcome

```text
Per-user notification category preferences (comments & reviews, run results, waiting approvals/deploys, agent sessions, repository/admin changes) are stored in a JSON column, default on for actionable items, and respected at notification creation time.
```

#### Amendment

None.

### P4

Outcome

```text
Notification mail is queued on the queue (not sent inline), includes the target URL, a mail failure never fails the action, preferences are respected, and SMTP/mail env configuration is documented.
```

#### Amendment

None.

### P5

Outcome

```text
P1
```

#### Amendment

None.

### P6

Outcome

```text
P2
```

#### Amendment

None.

### P7

Outcome

```text
P3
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
Participant resolver: each journey event kind maps to its recipients (CR participants+reviewers, owner/admins, issue author+commenters, gate deciders, agent dispatcher), actor excluded; tests prove an unrelated member receives nothing.
```

#### Promises

P5

#### Depends on

None.

#### Slice work

M

```text
Scoped notifications replace notify-all-members
```

##### Rework

None.

### S2

```text
Journey events derive a target URL (CR/run/issue/agent session/deployment/settings) carried on the notification payload and in the email; dashboard and notifications page link every item to its target.
```

#### Promises

P6

#### Depends on

None.

#### Slice work

M

```text
Every notification deep-links its target
```

##### Rework

None.

### S3

```text
The notifications list paginates 25 per page with next/prev in the URL; clicking a notification marks it read and opens the target; mark-all-read stays explicit; viewing the list never silently marks read; the shell badge counts unread honestly.
```

#### Promises

P6

#### Depends on

None.

#### Slice work

M

```text
Honest unread state with pagination
```

##### Rework

None.

### S4

```text
Users store per-category notification preferences in a JSON column (comments & reviews, run results, approvals/deploys, agent sessions, repository/admin), editable in Settings/account, default on for actionable items, consulted at creation time so suppressed categories write no notification and send no mail.
```

#### Promises

P7

#### Depends on

None.

#### Slice work

M

```text
Preferences that actually suppress
```

##### Rework

None.

### S5

```text
Notification mail goes through the mail queue instead of inline send, carries the target URL, a queue/mail failure never fails the triggering action, and mail env configuration (MAIL_MAILER/RESEND_API_KEY, log default) is documented.
```

#### Promises

P8

#### Depends on

None.

#### Slice work

S

```text
Queued, non-fatal, linked mail
```

##### Rework

None.

### S6

```text
The Notifications page and the dashboard notification section render links, unread styling, empty states and pagination with the shared components; Settings/account has a notification preferences section.
```

#### Promises

P6

P7

#### Depends on

None.

#### Slice work

M

```text
UI that links, paginates and shows unread honestly
```

##### Rework

None.
