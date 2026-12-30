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



### S2

##### Covers

P1

```text
A signed-in user with an active session submits a password change from Settings with a wrong current password, a valid new password, and its confirmation
```

```text
The change is refused with an inline error on the current-password field and nothing changes: the old password still signs the user in and the attempted new password does not
```

```text
A signed-in user cannot change their password without entering the current one; the refusal shows an inline field error and changes nothing. Status: authored oracle, observed RED (the password-change run failed at the business assertion - the settings password endpoint is not implemented yet)
```

##### Disposition

Tested

tests\/settings\.rs

a\_signed\_in\_user\_cannot\_change\_password\_with\_the\_wrong\_current\_password

```text
A password change with a wrong current password is accepted
```

###### Obligations

None.

##### Covers

P1

```text
A signed-in user submits a password change from Settings with the correct current password but a new password shorter than the registration minimum of 8 characters, confirmed
```

```text
The change is refused with an inline error on the password field and nothing changes: the old password still signs the user in and the short password does not
```

```text
A new password that breaks the registration password rules is refused with an inline error and the stored password is unchanged. Status: authored oracle, observed RED (the password-change run failed at the business assertion - the settings password endpoint is not implemented yet)
```

##### Disposition

Tested

tests\/settings\.rs

a\_signed\_in\_user\_cannot\_change\_password\_to\_a\_too\_short\_one

```text
A new password shorter than 8 characters is accepted
```

###### Obligations

None.

##### Covers

P1

```text
A signed-in user submits a password change from Settings with the correct current password and a valid new password whose confirmation does not match
```

```text
The change is refused with an inline error on the password field and nothing changes: the old password still signs the user in and the unconfirmed new password does not
```

```text
A new password must be entered twice to be accepted; a mismatched confirmation is refused with an inline error and the stored password is unchanged. Status: authored oracle, observed RED (the password-change run failed at the business assertion - the settings password endpoint is not implemented yet)
```

##### Disposition

Tested

tests\/settings\.rs

a\_signed\_in\_user\_must\_repeat\_the\_new\_password\_to\_change\_it

```text
An unconfirmed new password is accepted
```

###### Obligations

None.

##### Covers

P1

```text
A signed-in user with a second active session on another device submits a valid password change from Settings: correct current password, a valid new password, and its confirmation
```

```text
The change redirects; the session that submitted it stays signed in on its next request; the user's other session is a guest on its next request; the old password no longer signs in and the new password does
```

```text
Changing the password in Settings keeps the current session and revokes the user's other sessions, and replaces the credential. Status: authored oracle, observed RED (the password-change run failed at the business assertion - the settings password endpoint is not implemented yet)
```

##### Disposition

Tested

tests\/settings\.rs

a\_signed\_in\_user\_changes\_password\_and\_their\_other\_sessions\_are\_revoked

```text
The user's other session is still signed in after the password change
```

###### Obligations

None.

##### Covers

P1

```text
A guest who is not signed in posts a password change to the settings password endpoint
```

```text
The request is redirected away from the signed-in area, no one is signed in afterwards, and the stored password is unchanged (the old password still signs in)
```

```text
The password change is only reachable for a signed-in user; a guest is redirected away and nothing changes. Status: authored oracle, observed RED (the password-change run failed at the business assertion - the settings password endpoint is not implemented yet)
```

##### Disposition

Tested

tests\/settings\.rs

a\_guest\_cannot\_change\_any\_password

```text
A guest can change a password without signing in
```

###### Obligations

None.

### S3

##### Covers

P4

```text
On a fresh instance left at its default settings, a person submits the public registration form with a name, an email address, and a valid password
```

```text
Registration is allowed: the account is created and the person lands signed in on the dashboard, with no policy message
```

```text
Anyone can register on a fresh instance until an admin changes the policy; default open mode keeps the existing behavior. Status: authored oracle, observed GREEN (the retained open-mode test passes unchanged)
```

##### Disposition

Tested

tests\/auth\.rs

users\_register\_and\_land\_on\_the\_dashboard

```text
Registration is allowed in every mode regardless of the stored policy - this single default-mode case cannot tell
```

###### Obligations


##### Covers

P4

```text
An admin sets the instance registration mode to closed; a person then submits the public registration form with a name, an email, and a valid password
```

```text
The registration is refused with the registration-closed message shown on the register page; no account is created and the requester stays signed out
```

```text
Closed mode refuses registration with a clear message and creates no account. Status: authored oracle, observed RED (the registration run redirected to the dashboard instead of refusing - the register handler does not enforce the stored mode yet)
```

##### Disposition

Tested

tests\/auth\.rs

closed\_registration\_refuses\_new\_accounts\_with\_a\_clear\_message

```text
Closed mode accepts the registration and signs the requester in
```

###### Obligations


##### Covers

P4

```text
An admin sets the instance registration mode to invite-only; a person submits the public registration form without an invite
```

```text
The registration is refused with the invite-required message shown on the register page; no account is created and the requester stays signed out
```

```text
Invite-only mode without an invite refuses registration with a clear message and creates no account. Status: authored oracle, observed RED (the registration run redirected to the dashboard instead of refusing - the stored mode is not enforced yet)
```

##### Disposition

Tested

tests\/auth\.rs

invite\_only\_registration\_without\_an\_invite\_is\_refused\_with\_a\_clear\_message

```text
Invite-only mode without an invite accepts the registration
```

###### Obligations


##### Covers

P4

```text
An admin keeps registration open and sets the allowed email domains to example.com; a person submits the public registration form with an email at example.com
```

```text
The registration is allowed: the account is created and the person lands signed in on the dashboard
```

```text
Open mode with a domain allowlist accepts a listed domain, creates the account, and signs the person in. Status: authored oracle, observed GREEN (the allow case passes; the sibling refusal case stays RED until the policy is enforced)
```

##### Disposition

Tested

tests\/auth\.rs

open\_registration\_with\_a\_domain\_allowlist\_accepts\_a\_listed\_domain

```text
The domain allowlist is also enforced in closed or invite mode - this single open-mode case cannot tell
```

###### Obligations


##### Covers

P4

```text
An admin keeps registration open and sets the allowed email domains to example.com; a person submits the public registration form with an email at another domain
```

```text
The registration is refused with the domain-not-allowed message shown on the register page; no account is created and the requester stays signed out
```

```text
Open mode with a domain allowlist refuses an email outside the list with a clear message and creates no account. Status: authored oracle, observed RED (the registration run redirected to the dashboard instead of refusing - the domain allowlist is not enforced yet)
```

##### Disposition

Tested

tests\/auth\.rs

open\_registration\_with\_a\_domain\_allowlist\_refuses\_an\_email\_outside\_the\_list

```text
A non-listed email domain is accepted in open mode
```

###### Obligations


##### Covers

P4

```text
An admin on a closed instance tries to create an invite link for a colleague
```

```text
The admin can still reach invite creation while closed mode refuses public registrations
```

```text
Not observable yet: invite creation has no public port in this slice - the admin invite endpoint is declared to land with the invite and admin-page work, so no stimulus from the register boundary can reach it
```

##### Disposition

NotTested

```text
Invite creation is not exposed on any public port yet (no /admin invite route exists), so neither the public registration boundary nor a declared locator can observe it; the closed-mode refusal half of the promise is covered by the Tested rows
```

the invite slice that adds the admin invite\-creation port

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
