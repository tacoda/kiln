# Product brief: account\-admin

## Request

```text
## Outcome

A self-hosted kiln can be kept private and administered: users change their password, an instance admin manages accounts and access, and registration is open, invite-only, or closed by policy.

## Why now

There is no password change, no admin role, no registration control, and no way to disable a user or revoke access (review T-04/T-09, T-07). Anyone reaching the host can register. Closing these gaps is table stakes for self-hosting for a team.

## Requirements

- **Change password** in Settings: require current password, enforce the same password rules as registration, confirm new password; on success revoke other sessions if sessions are tracked or force re-login per current framework capability; inline errors.
- **Instance admin**:
  - Add `is_admin` to users (forward-only migration); set the oldest existing user as admin (fresh installs: first registered user is admin; document this).
  - Admin page (e.g. `/admin`, link in shell for admins only): list users (name, email, admin, disabled, created, last activity if available) and repositories (owner, created); actions: promote/demote admin (never allow demoting/deleting the last admin), disable/enable user (disabled users cannot log in, register tokens, or use existing tokens; existing sessions invalidated where possible), reset a user's password (set a temporary password shown once or require change), revoke a user's git tokens.
  - Admin actions are audited (an instance audit record or journey event where repo-scoped) and require admin authorization server-side; tests for 403 for non-admins and last-admin guard.
- **Registration control** (instance settings stored in DB or config, editable by admin):
  - Modes: `open`, `invite`, `closed`. Optional allowed email domains (enforced when non-empty in open mode; invite-only ignores? define clearly).
  - Invites: admin creates a single-use invite link for an email (or general) with expiry, shown once; `/register?invite=...` validates it; accepting creates the account and consumes the invite; invalid/expired invite shows a clear message. Invite list with used/expired state and revoke.
  - Closed mode refuses registration with a clear message; admin can still invite/create users.
- **Settings page information architecture**: group sections (Account/security, Git access tokens, Agent provider, Agent capabilities, Skills & plugins), show stored provider/base URL/model values, and add section navigation/anchor links. Provider connection test belongs to the shared agent credentials issue.
- Tests: password change validation; disabled login/token refusal; admin-only endpoints; last admin guard; registration modes + domain allowlist + invite lifecycle; migration/bootstrap admin.

## Acceptance criteria

- [ ] Password change works; users can see their account state.
- [ ] Admin page works for admins only, can manage users/repos, guards last admin, audits actions.
- [ ] Registration mode and domain allowlist enforced; invite links work once and expire; closed mode refuses.
- [ ] Settings page is grouped and shows stored values.
- [ ] Tests and E2E pass.

## Out of scope

OAuth/SSO, MFA, email-based password reset without SMTP (admin reset covers now), organization/team accounts.

## Dependencies

Independent of UI foundation except for listing components; recommended after `#2`.
```

## Work

L

```text
A self-hosted kiln instance is private and admin-able: password change, an instance admin who manages users and access, and policy-controlled registration with invites
```

### Rework

None.

## Promises

### P1

Outcome

```text
A user can change their password in Settings: current password required, the same password rules as registration enforced, new password confirmed, inline errors on failure, and other sessions revoked / re-login forced per framework capability
```

#### Amendment

None.

### P2

Outcome

```text
The instance has an admin role: the oldest existing user becomes admin via forward-only migration, and on a fresh install the first registered user is admin
```

#### Amendment

None.

### P3

Outcome

```text
An instance admin manages accounts and access from an admin page (list users and repositories; promote/demote admin with a last-admin guard; disable/enable users so they cannot log in or use tokens; reset a user's password; revoke git tokens), with admin-only server-side authorization (403 for non-admins) and audited actions
```

#### Amendment

None.

### P4

Outcome

```text
Registration is policy-controlled with modes open, invite, and closed plus an optional allowed-email-domains list enforced in open mode; closed mode refuses registration with a clear message while admins can still invite
```

#### Amendment

None.

### P5

Outcome

```text
Invites are single-use expiring links an admin creates for an email or generally and sees once; /register?invite=... validates the invite, consumes it on accept, and shows a clear message when invalid or expired; admins can list invites with used/expired state and revoke them
```

#### Amendment

None.

### P6

Outcome

```text
The Settings page is grouped into sections (Account/security, Git access tokens, Agent provider, Agent capabilities, Skills and plugins) with anchor navigation and shows stored provider, base URL, and model values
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
S1: After the users migration, the oldest existing user is the instance admin, and on a fresh install the first registered user becomes admin
```

#### Promises

P2

#### Depends on

None.

#### Slice work

None.

### S2

```text
S2: A logged-in user changes their password from Settings with current-password check, registration password rules, and confirmation; failures show inline errors
```

#### Promises

P1

#### Depends on

None.

#### Slice work

None.

### S3

```text
S3: Registration mode (open/invite/closed) and allowed email domains are stored as instance settings editable by an admin, and /register enforces them with clear messages; closed mode refuses while admins can still invite
```

#### Promises

P4

#### Depends on

S1

#### Slice work

None.

### S4

```text
S4: An admin creates a single-use expiring invite link shown once; /register?invite= validates, consumes, and reports invalid/expired clearly; invites are listed with state and can be revoked
```

#### Promises

P5

#### Depends on

S3

#### Slice work

None.

### S5

```text
S5: The /admin page (admins only, 403 otherwise) lists users and repositories and performs promote/demote with last-admin guard, disable/enable, password reset, and git-token revoke, auditing each action
```

#### Promises

P3

#### Depends on

S1

#### Slice work

None.

### S6

```text
S6: The Settings page is grouped into anchored sections (Account/security, Git access tokens, Agent provider, Agent capabilities, Skills and plugins) showing stored provider, base URL, and model values
```

#### Promises

P6

#### Depends on

S2

#### Slice work

None.
