# Acceptance brief: account\-admin

## Slices

### S1

##### Covers

P2

```text
On a fresh instance, one person registers through the public registration page with name Taylor, email taylor@example.com, and a valid password
```

```text
The registration is accepted and the new account is the instance admin: exactly one account exists and it carries the admin flag
```

```text
The first person to register on a fresh kiln instance is the instance admin. Status: authored oracle, observed RED (test failed: the users table has no admin flag yet) on cargo test --test admin bootstrap_admin -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

bootstrap\_admin\_promotes\_the\_first\_registered\_user

```text
The account row carries the admin flag in the database but the signed-in user's shared page props never surface it; that surface is the separate T4 obligation, not this row's promise
```

###### Obligations



##### Covers

P2

```text
On a fresh instance, two people register in sequence through the public registration page (taylor@example.com first, then abigail@example.com, both with valid passwords)
```

```text
The first registered account is the instance admin, the second is not, and exactly one admin exists among the two accounts
```

```text
Only the first registered person becomes instance admin; a second registration does not create another admin. Status: authored oracle, observed RED (test failed: the users table has no admin flag yet) on cargo test --test admin bootstrap_admin -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

bootstrap\_admin\_does\_not\_promote\_a\_second\_registered\_user

None.

###### Obligations


##### Covers

P2

```text
An instance with three pre-existing accounts (created before the admin role existed) is upgraded: the account-admin migration is pending and runs through the real migrate console entry
```

```text
The oldest existing account (lowest id) is the only admin after the upgrade: it carries the admin flag and the other two accounts do not, with exactly three accounts present
```

```text
Upgrading an existing kiln instance makes the oldest existing account the sole instance admin. Status: authored oracle, observed RED (test failed: the users table has no admin flag yet) on cargo test --test admin -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

upgrading\_the\_database\_promotes\_only\_the\_oldest\_existing\_account

None.

###### Obligations



## Expectations

### Rows

#### E1

##### Promises

P1

```text
In Settings a signed-in user can change their password only after entering the current password; the new password must satisfy the same rules as registration and be entered twice for confirmation; failures show inline errors next to the fields; and per framework capability the change revokes other sessions so the user must log in again.
```

```text
The promise does not define which sessions count as 'other' or how quickly revocation takes effect; that depends on framework capability and is not visible in the promise.
```

yes

None.

None.

#### E2

##### Promises

P2

```text
The instance has an admin role: on an existing instance the oldest existing user becomes admin via a forward-only migration, and on a fresh install the first registered user becomes admin.
```

```text
The promise does not define how 'oldest' breaks ties between users created at the same time, or what happens if that oldest user is later disabled or deleted.
```

yes

None.

None.

#### E3

##### Promises

P3

```text
An instance admin manages accounts and access from an admin page: list users and repositories; promote or demote admins with a last-admin guard; disable or enable users so a disabled user cannot log in or use tokens; reset a user's password; and revoke a user's git tokens. Non-admins get a 403 from server-side authorization on every admin action, and admin actions are audited.
```

```text
The promise does not state the audit record format, retention, or who besides admins may read the audit trail; only that actions are audited.
```

yes

None.

None.

#### E4

##### Promises

P4

```text
Registration is policy-controlled with modes open, invite, and closed, plus an optional allowed-email-domains list enforced in open mode; closed mode refuses registration with a clear message while admins can still invite.
```

```text
The promise does not say whether the allowed-email-domains list also constrains invite mode, or how subdomains of an allowed domain are treated.
```

yes

None.

None.

#### E5

##### Promises

P5

```text
Invites are single-use, expiring links that an admin creates for a specific email or generally and sees only once at creation; /register?invite=... validates the invite, consumes it when the registration is accepted, and shows a clear message when the invite is invalid or expired; admins can list invites with their used/expired state and revoke them.
```

```text
The promise does not state the default expiry duration for invites or what happens when an invited person registers in open mode without using the invite link.
```

yes

None.

None.

#### E6

##### Promises

P6

```text
The Settings page is grouped into sections (Account/security, Git access tokens, Agent provider, Agent capabilities, Skills and plugins) with anchor navigation between them, and the Agent provider section shows the stored provider, base URL, and model values.
```

```text
The promise does not describe the empty state shown when no agent provider is configured yet, or whether stored values are masked in the UI.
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
