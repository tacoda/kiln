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

### S4

##### Covers

P5

```text
An instance admin creates an invite bound to the email jess@example.com with a one-hour expiry from the admin invite form
```

```text
The creation redirects, the full register link is flashed once and shown on the first admin page load but not on a reload, the invite is listed as pending for its email, only the token's SHA-256 hash is stored and never the plain link, and one audit row records the creation
```

```text
An admin can create a single-use invite and see its link exactly once, with only the hash at rest and the action audited. Status: authored oracle, observed RED (the admin invite route does not exist yet: the create request is answered 404 and no link is flashed) on cargo test --test admin invite -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_creates\_an\_invite\_and\_sees\_the\_link\_exactly\_once

None.

###### Obligations


##### Covers

P5

```text
A signed-in non-admin visits the admin page and tries to create and to revoke an invite
```

```text
Every one of those requests is answered 403 and nothing changes: no new invite, no revocation, no audit row for the non-admin
```

```text
Only admins can reach the invite routes. Status: authored oracle, observed RED (the invite routes do not exist yet: the requests are answered 404 instead of 403) on cargo test --test admin invite -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_non\_admin\_cannot\_reach\_the\_invite\_routes

```text
A signed-out visitor is redirected to the login page instead of receiving 403; this row only covers signed-in non-admins
```

###### Obligations


##### Covers

P5

```text
An instance admin revokes an existing invite from the admin page
```

```text
The revocation redirects, the invite is marked revoked, the admin page lists it as revoked, and one audit row records the revocation
```

```text
An admin can revoke an invite and see it listed as revoked, with the action audited. Status: authored oracle, observed RED (the revoke route does not exist yet: 404) on cargo test --test admin invite -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_revokes\_an\_invite\_and\_it\_is\_listed\_as\_revoked

None.

###### Obligations



##### Covers

P5

```text
An account registers through a valid invite, and the admin then opens the admin page
```

```text
The registration succeeds and signs the person in, the invite is listed as used, and it names exactly the one account that registered through it
```

```text
A used invite is listed as used and points at the single account it created. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test admin invite -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_used\_invite\_is\_listed\_as\_used\_and\_names\_the\_account\_it\_created

None.

###### Obligations


##### Covers

P5

```text
An invite with a one-hour expiry passes its expiry, and the admin opens the admin page
```

```text
The invite is listed as expired
```

```text
An expired invite is listed as expired. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test admin invite -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_expired\_invite\_is\_listed\_as\_expired

None.

###### Obligations


##### Covers

P5

```text
Two people submit the public registration form at the same time carrying the same valid invite token, then a third person tries the same token afterwards
```

```text
Exactly one of the two racing registrations creates an account and consumes the invite (the invite names exactly that account), and the later attempt with the same token is refused with the invite-invalid message and creates nothing
```

```text
One invite authorizes at most one registration, even under two concurrent registrations. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test admin invite -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

two\_concurrent\_registrations\_with\_one\_invite\_create\_exactly\_one\_account

```text
In the race the losing registration is refused with a generic error instead of the invite-invalid message; only the post-race attempt checks the message
```

###### Obligations



##### Covers

P5

```text
The instance is set to invite-only registration; an admin creates a valid invite and a person submits the public registration form carrying that invite link
```

```text
The registration is allowed: the account is created, the person lands signed in on the dashboard, and the invite is consumed
```

```text
Invite-only mode accepts a valid invite. Status: authored oracle, observed RED (no invite can be created yet: the admin invite route is 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

invite\_only\_registration\_with\_a\_valid\_invite\_creates\_the\_account

None.

###### Obligations


##### Covers

P5

```text
The instance is set to closed registration; an admin creates a valid invite and a person submits the public registration form carrying that invite link
```

```text
The registration is allowed: the account is created and the person lands signed in on the dashboard
```

```text
Closed mode still accepts a valid invite, so an admin can add people to a closed instance. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

closed\_registration\_with\_a\_valid\_invite\_creates\_the\_account

```text
Closed mode accepts the valid invite but also accepts registrations without any invite; the no-invite closed refusal is covered by the separate registration-policy row
```

###### Obligations


##### Covers

P5

```text
The instance keeps a domain allowlist of example.com; an admin creates a valid general invite and a person registers with an email at another domain carrying that invite
```

```text
The registration is allowed: the account is created and the person lands signed in; the domain allowlist does not apply to invite registrations
```

```text
A valid invite authorizes any email in any mode; the domain allowlist applies only to open-mode registrations without an invite. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

a\_valid\_invite\_allows\_registration\_even\_outside\_the\_domain\_allowlist

None.

###### Obligations


##### Covers

P5

```text
A person submits the public registration form carrying an invite token that was never issued
```

```text
The registration is refused with the invite-invalid message shown on the register page; no account is created and the requester stays signed out
```

```text
An unknown invite token is refused with a clear invite-invalid message. Status: authored oracle, observed RED (the register port ignores the invite token and accepts the registration, redirecting to the dashboard) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

registering\_with\_an\_unknown\_invite\_token\_is\_refused\_with\_a\_clear\_message

```text
An unknown token is refused but a used, revoked, or expired token would be accepted; those states have their own rows
```

###### Obligations


##### Covers

P5

```text
A person registers through a valid invite, then a second person submits the public registration form carrying the same invite link
```

```text
The first registration creates the account and consumes the invite; the second is refused with the invite-invalid message, creates no account, stays signed out, and the invite still names only the first account
```

```text
A consumed invite cannot authorize a second registration. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

registering\_twice\_with\_one\_invite\_creates\_only\_the\_first\_account

None.

###### Obligations



##### Covers

P5

```text
An admin revokes a valid invite, then a person submits the public registration form carrying that invite link
```

```text
The registration is refused with the invite-invalid message shown on the register page; no account is created, the requester stays signed out, and the refusal does not consume the invite
```

```text
A revoked invite no longer authorizes registration. Status: authored oracle, observed RED (the revoke and invite routes do not exist yet: 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

registering\_with\_a\_revoked\_invite\_is\_refused\_with\_a\_clear\_message

None.

###### Obligations



##### Covers

P5

```text
A one-hour invite passes its expiry, then a person submits the public registration form carrying that invite link
```

```text
The registration is refused with the invite-invalid message shown on the register page; no account is created, the requester stays signed out, and the refusal does not consume the invite
```

```text
An expired invite no longer authorizes registration. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

registering\_with\_an\_expired\_invite\_is\_refused\_with\_a\_clear\_message

None.

###### Obligations



##### Covers

P5

```text
An admin creates an invite bound to jess@example.com, and a person submits the public registration form carrying that link but with a different email
```

```text
The registration is refused with the invite-invalid message shown on the register page; no account is created, the requester stays signed out, and the refusal does not consume the invite
```

```text
An email-bound invite refuses a mismatched email. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

an\_email\_bound\_invite\_refuses\_a\_mismatched\_email

None.

###### Obligations


##### Covers

P5

```text
An admin creates an invite bound to jess@example.com, and a person registers with exactly that email carrying the invite link
```

```text
The registration is allowed: the account is created, the person lands signed in on the dashboard, and the invite is consumed
```

```text
An email-bound invite allows its matching email. Status: authored oracle, observed RED (no invite can be created yet: 404) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

an\_email\_bound\_invite\_allows\_the\_matching\_email

None.

###### Obligations


##### Covers

P5

```text
A person opens the public register page carrying an invite token that was never issued
```

```text
The register page itself shows the invite-invalid message
```

```text
The register page reports an invalid invite token on sight. Status: authored oracle, observed RED (the register page ignores the invite token and renders the form without any message) on cargo test --test auth invite -- --test-threads=1
```

##### Disposition

Tested

tests\/auth\.rs

the\_register\_page\_reports\_an\_invalid\_invite\_token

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
