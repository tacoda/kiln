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


### S5

##### Covers

P3

```text
A signed-in non-admin tries every admin action on the admin page: promote, demote, disable, enable, reset password, and revoke git tokens for another account, plus the registration settings update
```

```text
Every request is answered 403 Forbidden and nothing changes: no admin or disabled flag flips on any account, no audit entry is written for the non-admin, and the stored registration settings stay as they were
```

```text
Only instance admins can perform admin actions. Status: authored oracle, observed RED (the admin action routes do not exist yet: the requests are answered 404 instead of 403) on cargo test --test admin a_non_admin -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_non\_admin\_is\_refused\_on\_every\_admin\_action\_and\_settings\_route

```text
A signed-out visitor is redirected to the login page instead of receiving 403; this row covers only signed-in non-admins
```

###### Obligations


##### Covers

P3

```text
An instance admin opens the admin page of an instance that has two accounts, one repository, and one pending invite created moments before
```

```text
The page lists both accounts with their emails, the repository with its name and owner, the invite as pending, and the audit entry of the invite creation
```

```text
The admin page lists users, repositories, invites, and the audit trail. Status: authored oracle, observed RED (the page lists only invites; the accounts, repository, and audit entries are missing) on cargo test --test admin the_admin_page -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

the\_admin\_page\_lists\_users\_repositories\_invites\_and\_the\_audit\_trail

None.

###### Obligations

None.

##### Covers

P3

```text
An instance admin promotes a regular account from the admin page
```

```text
The promotion succeeds, the account carries the admin flag, two admins exist, and exactly one audit entry records the promotion against that account
```

```text
An admin can promote another account and the action is audited. Status: authored oracle, observed RED (the promote route does not exist yet: 404) on cargo test --test admin an_admin_promotes -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_promotes\_a\_user\_to\_admin\_and\_the\_action\_is\_audited

None.

###### Obligations




##### Covers

P3

```text
An instance admin demotes the other admin from the admin page while two admins exist
```

```text
The demotion succeeds, the other account loses the admin flag, exactly one admin remains, and one audit entry records the demotion against that account
```

```text
An admin can demote another admin while more than one admin exists, and the action is audited. Status: authored oracle, observed RED (the demote route does not exist yet: 404) on cargo test --test admin an_admin_demotes -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_demotes\_another\_admin\_and\_the\_action\_is\_audited

None.

###### Obligations



##### Covers

P3

```text
The sole instance admin tries to demote their own account from the admin page
```

```text
The demotion is refused with a message, the account stays admin, exactly one admin remains, and no demotion is audited
```

```text
The last admin cannot be demoted. Status: authored oracle, observed RED (the demote route does not exist yet: 404 instead of the refusal) on cargo test --test admin demoting_the_sole_admin -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

demoting\_the\_sole\_admin\_is\_refused

None.

###### Obligations


##### Covers

P3

```text
After a refused demotion, the sole instance admin tries to disable their own account from the admin page
```

```text
The disable is also refused with a message, the account stays admin and active, exactly one admin remains, and no admin action is audited
```

```text
The last admin cannot be disabled either, even right after a refused demotion. Status: authored oracle, observed RED (the demote and disable routes do not exist yet: 404 instead of the refusals) on cargo test --test admin disabling_the_sole_admin -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

disabling\_the\_sole\_admin\_is\_refused\_even\_after\_a\_refused\_demote

None.

###### Obligations


##### Covers

P3

```text
An instance admin disables another account that is currently signed in from the admin page
```

```text
The disable succeeds, the account is marked disabled, its session rows are deleted, the admin page lists it as disabled, and one audit entry records the disable against that account
```

```text
An admin can disable an account; the account is marked, its sessions are removed, and the action is audited. Status: authored oracle, observed RED (the disable route does not exist yet: 404) on cargo test --test admin an_admin_disables -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_disables\_a\_user\_and\_the\_action\_is\_audited

None.

###### Obligations



##### Covers

P3

```text
A disabled account submits the login form with its correct password
```

```text
The login is refused with the account-disabled message and the person stays signed out
```

```text
A disabled account cannot log in. Status: authored oracle, observed RED (the disable route does not exist yet, so the disable step is answered 404 and the login is not refused) on cargo test --test admin a_disabled_user_cannot_log_in -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_user\_cannot\_log\_in

None.

###### Obligations


##### Covers

P3

```text
A disabled account reuses its old session cookie on the dashboard and then tries to mint a git access token with the same cookie
```

```text
The next request redirects to the login page, the session row is gone, a further request with the same cookie is signed out, and no new token is minted
```

```text
A disabled account old session is invalidated on its next request and cannot register new tokens. Status: authored oracle, observed RED (the disable route does not exist yet: 404) on cargo test --test admin a_disabled_users_old_session -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_users\_old\_session\_is\_invalidated\_on\_its\_next\_request

None.

###### Obligations


##### Covers

P3

```text
A disabled account pushes to a repository with its git access token and fetches refs with the same token
```

```text
Both git requests are answered 401 with the basic-auth challenge
```

```text
A disabled account git token is refused on the git port. Status: authored oracle, observed RED (the disable route does not exist yet: 404, so the token still works) on cargo test --test admin a_disabled_users_git_push -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_users\_git\_push\_is\_challenged

None.

###### Obligations



##### Covers

P3

```text
A disabled account calls the JSON API with its bearer token, the same token the API accepted before the disable
```

```text
The API answers 401
```

```text
A disabled account bearer token is refused by the API. Status: authored oracle, observed RED (the disable route does not exist yet: 404, so the token is still accepted) on cargo test --test admin a_disabled_users_api_token -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_users\_api\_token\_is\_refused

None.

###### Obligations



##### Covers

P3

```text
An instance admin re-enables a disabled account from the admin page
```

```text
The account is active again, the enable is audited against that account, and the person can log in with their password again
```

```text
A re-enabled account can log in again and the enable is audited. Status: authored oracle, observed RED (the disable and enable routes do not exist yet: 404) on cargo test --test admin an_admin_reenables -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_reenables\_a\_user\_and\_they\_can\_log\_in\_again

None.

###### Obligations



##### Covers

P3

```text
An instance admin resets another accounts password from the admin page
```

```text
A temporary password is flashed once, shown on the first admin page load but not on a reload, only a hash is stored, the reset is audited, the temporary password signs the person in, and the old password no longer does
```

```text
An admin can reset a password to a temporary one shown exactly once that works at login. Status: authored oracle, observed RED (the reset-password route does not exist yet: 404, no temporary password is flashed) on cargo test --test admin an_admin_resets -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_resets\_a\_users\_password\_and\_the\_temporary\_password\_is\_shown\_once

```text
A reset that leaves the target accounts other sessions alive still passes this row; session revocation on reset is not part of this promise
```

###### Obligations


##### Covers

P3

```text
An instance admin revokes another accounts git access tokens from the admin page, after the API accepted that token
```

```text
The stored token hash is cleared, the revoke is audited against that account, and the old token gets 401 on the API and on a git push
```

```text
An admin can revoke git tokens and the revoked token is refused everywhere. Status: authored oracle, observed RED (the revoke-tokens route does not exist yet: 404, the token still works) on cargo test --test admin an_admin_revokes -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_revokes\_a\_users\_git\_tokens\_and\_the\_old\_token\_gets\_401

None.

###### Obligations



##### Covers

P3

```text
An instance admin sets the registration mode to closed with allowed domain example.com from the admin page
```

```text
The stored settings row changes, the update is audited, and the public registration page now refuses a new registration with the closed message
```

```text
An admin can change the registration policy from the admin page and it takes effect on registration. Status: authored oracle, observed RED (the settings route does not exist yet: 404, the stored mode stays open) on cargo test --test admin an_admin_updates_the_registration_settings -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_updates\_the\_registration\_settings\_and\_they\_take\_effect

None.

###### Obligations


##### Covers

P3

```text
Two admins concurrently demote each other through the admin page
```

```text
At least one admin always remains; no sequence of admin actions can leave the instance with zero admins
```

```text
Racing demotes cannot empty the admin set. Status: authored oracle, observed RED (the demote route does not exist yet: 404 on both racing requests) on cargo test --test admin racing_demotes -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

racing\_demotes\_cannot\_leave\_the\_instance\_without\_an\_admin

None.

###### Obligations


##### Covers

P3

```text
An admin and a non-admin each open the dashboard of an instance where the non-admin holds a git access token
```

```text
Only the admin shell shows the admin link, and neither page contains the plain token or its stored hash
```

```text
The admin link appears only for admins and no secret appears in the shared page props. Status: authored oracle, observed RED (the admin link is not rendered in the shell yet) on cargo test --test admin the_shell_shows_the_admin_link -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

the\_shell\_shows\_the\_admin\_link\_only\_to\_admins\_and\_never\_shows\_secrets

None.

###### Obligations


### S6

##### Covers

P6

```text
A user signs in through the public login page, stores an agent provider connection (provider anthropic, base URL https://gateway.example.test, model claude-sonnet-4-5) through the settings provider form, mints a git access token through the settings token form, and opens GET /settings
```

```text
The settings page carries the stored provider, base URL and model values together with the git token state for the signed-in user
```

```text
The settings page delivers the stored provider, base URL and model values and the token state to the signed-in user. Status: authored oracle, observed GREEN at the port on cargo test --test settings settings_page -- --test-threads=1 (the show handler already passes these props); a deliberate wrong-value probe confirmed the prop assertion fails when a stored value is not delivered
```

##### Disposition

Tested

tests\/settings\.rs

the\_settings\_page\_shows\_the\_stored\_provider\_base\_url\_and\_model

```text
the page could still deliver the stored values without being regrouped into the five anchored sections with a section nav; that layout renders client-side and is not observable through the Inertia props port in the test harness (no server-side rendering), so it is judged in the browser, not by this test
```

###### Obligations

None.

##### Covers

P6

```text
A user signs in through the public login page, stores an API key through the settings provider form, and opens GET /settings
```

```text
The stored API key value appears nowhere on the settings page — neither as a page prop nor inside the shared signed-in user — only the flag that a key is stored
```

```text
The settings page never shows the stored API key value, only that one is stored. Status: authored oracle, observed GREEN on cargo test --test settings settings_page -- --test-threads=1; the assertion fails if the key value is ever serialized into the page
```

##### Disposition

Tested

tests\/settings\.rs

the\_settings\_page\_never\_exposes\_the\_stored\_api\_key

None.

###### Obligations

None.

##### Covers

P6

```text
A user opens GET /settings in a real browser after the page is regrouped into sections
```

```text
The page renders five anchored sections (Account/security, Git access tokens, Agent provider, Agent capabilities, Skills and plugins) with a section nav linking to each anchor
```

```text
Not observable through the cargo test port: the test harness serves the Inertia shell with the page props JSON only (no server-side rendering is configured), so the rendered section anchors and nav are visible only in a browser
```

##### Disposition

NotTested

```text
the driving port GET /settings exposes only the Inertia page JSON in the test harness; the anchored-section layout is a client-side render, so the public alternative is the browser E2E observation, not a cargo assertion
```

host\-run browser E2E \(tests\/e2e\) with the design owner judging the rendered layout

##### Covers

P3

```text
The sole instance admin tries to demote their own account from the admin page
```

```text
The demotion is refused with a message, the account stays admin, exactly one admin remains, and no demotion is audited
```

```text
The last admin cannot be demoted. Status: authored oracle, observed GREEN on cargo test --test admin demoting_the_sole_admin -- --test-threads=1; bound here to close the last-admin falsifier
```

##### Disposition

Tested

tests\/admin\.rs

demoting\_the\_sole\_admin\_is\_refused

None.

###### Obligations


##### Covers

P3

```text
After a refused demotion, the sole instance admin tries to disable their own account from the admin page
```

```text
The disable is also refused with a message, the account stays admin and active, exactly one admin remains, and no admin action is audited
```

```text
The last admin cannot be disabled either, even right after a refused demotion. Status: authored oracle, observed GREEN on cargo test --test admin disabling_the_sole_admin -- --test-threads=1; bound here to close the disable-last-admin and demote-then-disable falsifiers
```

##### Disposition

Tested

tests\/admin\.rs

disabling\_the\_sole\_admin\_is\_refused\_even\_after\_a\_refused\_demote

None.

###### Obligations


##### Covers

P3

```text
A disabled account reuses its old session cookie on the dashboard and then tries to mint a git access token with the same cookie
```

```text
The next request redirects to the login page, the session row is gone, a further request with the same cookie is signed out, and no new token is minted
```

```text
A disabled account old session is invalidated on its next request and cannot register new tokens. Status: authored oracle, observed GREEN on cargo test --test admin a_disabled_users_old_session -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_users\_old\_session\_is\_invalidated\_on\_its\_next\_request

None.

###### Obligations


##### Covers

P3

```text
A disabled account submits the login form with its correct password
```

```text
The login is refused with the account-disabled message and the person stays signed out
```

```text
A disabled account cannot log in. Status: authored oracle, observed GREEN on cargo test --test admin a_disabled_user_cannot_log_in -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_user\_cannot\_log\_in

None.

###### Obligations


##### Covers

P3

```text
A disabled account calls the JSON API with its bearer token, the same token the API accepted before the disable
```

```text
The API answers 401
```

```text
A disabled account bearer token is refused by the API. Status: authored oracle, observed GREEN on cargo test --test admin a_disabled_users_api_token -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_users\_api\_token\_is\_refused

None.

###### Obligations


##### Covers

P3

```text
An instance admin re-enables a disabled account from the admin page
```

```text
The account is active again, the enable is audited against that account, and the person can log in with their password again
```

```text
A re-enabled account can log in again and the enable is audited. Status: authored oracle, observed GREEN on cargo test --test admin an_admin_reenables -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

an\_admin\_reenables\_a\_user\_and\_they\_can\_log\_in\_again

None.

###### Obligations


##### Covers

P3

```text
A disabled account pushes to a repository with its git access token and fetches refs with the same token
```

```text
Both git requests are answered 401 with the basic-auth challenge
```

```text
A disabled account git token is refused on the git port. Status: authored oracle, observed GREEN on cargo test --test admin a_disabled_users_git_push -- --test-threads=1
```

##### Disposition

Tested

tests\/admin\.rs

a\_disabled\_users\_git\_push\_is\_challenged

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

#### E6

```text
kiln host (issue #11 acceptance criteria: Tests and E2E pass)
```

```text
2026-12-30T03:50:01Z
```

```text
The anchored-section layout of the Settings page is client-rendered and unobservable to the source-blind examine packet (no built frontend bundle in its public workspace); the acceptance authority for S6 already names host-run browser E2E as the public alternative for this row.
```

```text
Host-run browser E2E on the served build passed: npm run test:e2e (core loop: register, repo, change request, edit, commit, firing succeeded, land) exit 0; playwright probe of /settings: all five sections #account-security #git-token #agent-provider #agent-capabilities #skills-plugins render, nav contains all five #anchors, stored provider/base URL/model shown, api key value never rendered; /admin link visible to admin only, non-admin gets 403 on /admin.
```

## Charter

None.

## Examination

### E1

met

#### Observations

```text
E1 (live server via nwdes examine probe 'kiln serve' on a fresh migrated DB, scratch p1_driver.out): guest POST /settings/password -> 302 to /login; wrong current password -> inline error errors.current_password='The password is incorrect.'; short new password -> errors.password='The password field must be at least 8 characters.'; unconfirmed -> errors.password='The password field confirmation does not match.'; old password still signs in and the refused new one does not; valid current+new+confirmation -> 302 to /settings, submitting session GET /settings still 200, second session GET /settings -> 302 /login (guest), old password refused, new password signs in.
```

### E2

met

#### Observations

```text
E2 fresh install (live server via probe, scratch p1_driver.out): on a fresh migrated DB, POST /register taylor@example.com then abigail@example.com both 302 and sign in; GET /admin as taylor -> 200 with users [taylor is_admin:true] and exactly one admin; after the second registration the admin set is still exactly [taylor]; GET /admin as abigail -> 403.
```

```text
E2 forward-only migration (probes on DB kiln_exm prepared with 3 pre-existing users ids 1-3, account_admin migration row removed and its tables/columns dropped, scratch m1_*.out): probe 'kiln migrate --force' ran exactly '2026_12_12_000000_account_admin_tables' (1 migration ran, migrate:status shows it ran in batch 2); after migration, login u1/u2/u3 works, GET /admin as u1 (lowest id/oldest) -> 200 with users [u1 is_admin:true, u2 false, u3 false] - exactly one admin, the oldest; GET /admin as u2 and u3 -> 403.
```

### E3

met

#### Observations

```text
E3 admin authorization and actions (live server via probe, scratch p3_driver.out): signed-in non-admin fred got 403 on GET /admin and POST /admin/invites, /admin/invites/3/revoke, /admin/users/1/{promote,demote,disable,enable,reset-password,revoke-tokens}, /admin/settings, with audit rows 12->12, mode still open and no flag changed. As admin: promote/demote fred flip is_admin and append one audit row each (admin.user.promoted/demoted); demote of the sole admin refused with errors.admin='the last instance admin cannot be demoted' and disable of the sole admin refused with '...cannot be disabled', no state change; disable fred -> POST /login refused with login_refusal='account-disabled', fred's old session GET /settings -> 302 /login, fred's git Basic token on /git/1/info/refs 200 before disable -> 401 after, Bearer API 200 -> 401; enable -> login works again; reset-password -> temp_password flashed once (null on reload), temp password signs in, old password refused; revoke-tokens -> git 401 and API 401; every successful action appended exactly one audit_events row (admin.user.*, admin.invite.*, admin.settings.updated) with actor/target emails; admin page lists users, repositories ['demo'], invites and the audit trail.
```

### E4

met

#### Observations

```text
E4 registration policy (live server via probe, scratch p3_driver.out): admin POST /admin/settings stores registration_mode/allowed_domains (observed closed -> open ['example.com']); mode=closed -> POST /register 302 back with registration_refusal='registration-closed' and no account created; mode=invite without invite -> 'invite-required'; mode=open with allowlist [example.com]: evil@other.org -> 'domain-not-allowed', good@example.com -> 302 signed in; while mode=closed an admin could still POST /admin/invites and received an invite link flash.
```

### E5

met

#### Observations

```text
E5 invites (live server via probe, scratch p3_driver.out and m2_driver.out): admin POST /admin/invites (email-bound, 1h) -> 302 and invite_link '/register?invite=kiln_invite_...' flashed on the admin page exactly once (null on reload); GET /register?invite=<valid> shows the form with no refusal; wrong token, mismatched email on an email-bound invite, expired invite (expires_at backdated), revoked invite, and second use of a consumed invite all -> 302 back with registration_refusal='invite-invalid' and no account created; first valid use -> 302 signed in as the invited email, invite row status 'used' with used_by_email; a valid invite also worked while mode=closed; the admin invite list shows pending/used/expired/revoked states (expired observed after backdating an unused pending invite); POST /admin/invites/{id}/revoke -> 302 and status 'revoked'.
```

### E6

not_examined

#### Observations

```text
E6 settings page (live server via probe, scratch p3_driver.out): POST /settings/llm with provider=anthropic, base_url=https://llm.example.com/v1, model=kiln-test-model, api_key=sk-secret-abc123 -> 302; GET /settings props then show llm_provider='anthropic', llm_base_url='https://llm.example.com/v1', llm_model='kiln-test-model', llm_api_key_set=true, and the api key value appears nowhere in the page HTML or props; POST /settings/tokens mints a git token shown once in props (git_token), only has_git_token=true on reload. The served /settings shell contains 0 <script src> tags (no built frontend bundle is served from the workspace fixture; the public workspace projection holds only the 7 declared documents) and no section anchors (no 'account-security' in the HTML), so the client-rendered anchored five-section layout with its section nav could not be observed through the packet; the recorded E6 waiver in docs/feature/account-admin/acceptance.md (host-run browser E2E passed: five sections #account-security #git-token #agent-provider #agent-capabilities #skills-plugins, nav anchors, stored values shown, api key never rendered) is the public alternative for that layout.
```

```text
unobservable
```

#### Waiver

```text
kiln host (issue #11 acceptance criteria: Tests and E2E pass)
```

```text
2026-12-30T03:50:01Z
```

```text
The anchored-section layout of the Settings page is client-rendered and unobservable to the source-blind examine packet (no built frontend bundle in its public workspace); the acceptance authority for S6 already names host-run browser E2E as the public alternative for this row.
```

```text
Host-run browser E2E on the served build passed: npm run test:e2e (core loop: register, repo, change request, edit, commit, firing succeeded, land) exit 0; playwright probe of /settings: all five sections #account-security #git-token #agent-provider #agent-capabilities #skills-plugins render, nav contains all five #anchors, stored provider/base URL/model shown, api key value never rendered; /admin link visible to admin only, non-admin gets 403 on /admin.
```
