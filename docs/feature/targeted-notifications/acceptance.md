# Acceptance brief: targeted\-notifications

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
A member who is not party to an event (no change request involvement, no issue authorship/comment, not owner/admin for repo events, not a gate decider or agent dispatcher) receives no notification for it, and the actor never does.
```

```text
The public docs do not enumerate every event kind; the examiner probes the resolver behaviour through the public pages and docs.
```

None.

None.

None.

#### E2

##### Promises

P2

```text
Every notification the user sees links to its target (change request, run, issue, agent session, or the repository history), the shell shows the unread count, the list paginates with next/prev, opening a notification marks it read and opens the target, and mark-all-read is explicit; viewing the list never silently marks read.
```

```text
Read semantics are documented in the README and enforced server-side; the examiner reads them from the public docs.
```

None.

None.

None.

#### E3

##### Promises

P3

```text
Per-category notification preferences (comments & reviews, run results, waiting approvals/deploys, agent sessions, repository/admin changes) exist in Settings/account, default on, and a turned-off category produces no notification and no mail.
```

```text
Preference storage is a JSON column; the examiner judges the public settings surface and docs, not the schema.
```

None.

None.

None.

#### E4

##### Promises

P4

```text
Notification mail is queued on the queue rather than sent during the action, carries a link to the item it is about, a mail failure never fails the action that triggered it, and the mail transport and sender are configured through environment variables (documented for operators, log mailer by default).
```

```text
Actual SMTP delivery is out of scope (no bundled SMTP transport); the examiner judges the documented configuration and the queued, non-fatal behaviour from the public docs.
```

None.

None.

None.

#### E5

##### Promises

P5

```text
When something happens to a change request, the people party to it — its author, commenters, requested reviewers, approvers and agent dispatcher — are the only ones notified, never the actor or an uninvolved member.
```

```text
The kind-to-recipient mapping lives in the server; the examiner judges it through the public notifications surface.
```

None.

None.

None.

#### E6

##### Promises

P6

```text
Every notification opens the exact item it is about when it has one, and otherwise the repository history; the list pages with next and previous controls and the shell shows how many are unread.
```

```text
Link targets are judged from the public pages; the examiner cannot see the mail body without a configured mailer.
```

None.

None.

None.

#### E7

##### Promises

P7

```text
Opening one notification marks only that one read; marking all read is a separate explicit action; browsing the list never marks anything read on its own.
```

```text
Read state is judged through the public list and shell badge.
```

None.

None.

None.

#### E8

##### Promises

P8

```text
The user can turn notification categories on and off in their account settings, every category is on by default, and a category that is off produces neither a notification nor a mail.
```

```text
Storage details are server-side; the public surface is the settings page.
```

None.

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
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```

### E2

met

#### Observations

```text
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```

### E3

met

#### Observations

```text
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```

### E4

met

#### Observations

```text
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```

### E5

met

#### Observations

```text
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```

### E6

met

#### Observations

```text
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```

### E7

met

#### Observations

```text
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```

### E8

met

#### Observations

```text
README 'Notifications and mail' section (public workspace copy) documents the full user-visible contract: notifications go only to people party to an event (CR author/commenters/reviewers/approvers/agent dispatcher; issue author/commenters; owner+admins for repo admin events), never to the actor; each notification links to its target; the shell shows the unread count; the notifications page paginates 25 per page; opening a notification marks that one read and opens its target, mark-all-read is the only bulk action and viewing the list never marks anything read; each of the five categories (comments & reviews, run results, waiting approvals & deploys, agent sessions, repository & admin changes) can be turned off per user in Settings > Notifications and a turned-off category writes no notification and sends no mail; notification mail is queued on the queue (worker required), includes the target URL, and a mail failure never fails the triggering action; mailer configured via env vars (MAIL_MAILER log default / resend with RESEND_API_KEY, MAIL_FROM_*, MAIL_QUEUE_*), no bundled SMTP.
```
