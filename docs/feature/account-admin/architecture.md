# Architecture brief: account\-admin

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Storage: forward-only migrations add users.is_admin (boolean, default false, not null) and users.disabled_at (nullable timestamp; null = active), and create instance_settings (singleton row: registration_mode string, allowed_domains json array), invites (token_hash unique, email nullable, expires_at, used_at/used_by nullable, revoked_at nullable, created_by), and audit_events (actor_id, action, target_user_id nullable, summary, created_at). The same migration sets is_admin=true for the oldest user (MIN(id)); forward-only, no down.
```

#### D2

```text
Bootstrap: on a fresh install the first registered user becomes admin — register runs in a transaction that promotes the new user when no admin exists (count(is_admin)=0). Documented: oldest existing user is admin after migration; first registered user is admin on fresh installs.
```

#### D3

```text
Admin authorization: UserPolicy::admin (user.is_admin) lives beside the User model; every /admin route and admin action calls user.authorize(UserPolicy::admin, &()) which aborts 403 for non-admins; the shell shows the /admin link only when auth.user.is_admin (UI hiding is not authorization).
```

#### D4

```text
Disabled enforcement at three choke points: (1) login handler refuses a disabled user with a clear message before attempt; (2) new web middleware appended to the Authenticate group re-loads the session user each request and, when disabled, invalidates the session and redirects to /login with a message — authoritative for session auth on any driver; (3) support::git_token::authenticate and authenticate_bearer return None for a disabled user, so git (git.rs) and API bearer auth get 401. Disable also deletes rows from the framework sessions table where user_id = target (SESSION_DRIVER=database).
```

#### D5

```text
Registration policy as one pure decision over (mode, allowed_domains, invite, email): a valid invite (unused, unrevoked, unexpired, and email-bound invites match the registering email) allows registration in ANY mode including closed; without an invite, registration is allowed only in open mode and, when allowed_domains is non-empty, only for emails whose domain is in the list. Invite mode without invite refuses with an invite-required message; closed mode without invite refuses with a registration-closed message. Domain allowlist is enforced only in open mode without invite — invites are admin-vouched (resolves the request open question). Settings live in the DB singleton row, default open + empty domains so existing instances keep current behavior until an admin edits them.
```

#### D6

```text
Invites: token kiln_invite_ + 32 random chars; only its SHA-256 is stored (invites.token_hash, unique) and the full /register?invite= link is flashed to the admin exactly once (same pattern as the git token). Consume is a single atomic conditional UPDATE (set used_at/used_by WHERE id AND used_at IS NULL AND revoked_at IS NULL AND expires_at > now) returning affected-rows==1, executed in the same DB transaction as user creation; otherwise the register handler refuses with a clear invalid-or-expired message. Revoke sets revoked_at; expiry is derived from expires_at.
```

#### D7

```text
Audit: admin actions write one audit_events row in the same transaction as the action (kinds: admin.user.promoted/demoted/disabled/enabled/password_reset/tokens_revoked, admin.invite.created/revoked, admin.settings.updated), with actor_id and target. journey_events stays repo-scoped (its repository_id is non-nullable), so instance-level audit gets its own table.
```

#### D8

```text
Password change: POST /settings/password with input { current_password: Password #[validate(required, current_password)], password: Password #[validate(required, min_length(8), confirmed)] } — the same rules registration applies to NewUser.password (required, min_length(8)) plus confirmation. The handler calls auth.update_password, which stores the new hash; the framework password-hash fingerprint in each session/remember-me cookie then automatically revokes every other session. Inline errors come from Inertia validation errors (assert_invalid pattern).
```

#### D9

```text
Last-admin guard: demoting OR disabling the sole remaining admin is refused (disabling the last admin would otherwise bypass the demote guard and lock the instance). The guard runs in a transaction that first locks all admin rows (SELECT id FROM users WHERE is_admin ORDER BY id FOR UPDATE), then requires admin count > 1 before clearing is_admin or setting disabled_at on an admin; otherwise it refuses with a clear message. Admin password reset: the admin generates a temporary password, stored hashed via the same PasswordHash path and shown once via flash on /admin; the user signs in and can change it in Settings. Git-token revoke sets users.git_token_hash = NULL.
```

#### D10

```text
Formal claim mapping: (a) invite single-use lifecycle and (b) last-admin invariant over concurrent actors map to a Quint state model — checker missing on this host (quint not installed, no tla2tools.jar for TLC), so those two claims are INDETERMINATE pending install or human waiver; construction (atomic conditional consume in one transaction; admin-row-locking transaction) closes the app-level windows and a real concurrency test covers the DB-atomicity residue. Registration policy, bootstrap-admin, and disabled-refusal are closed finite-domain claims covered by exhaustive examples. Liveness: no liveness claim — all flows are bounded synchronous HTTP request/response with no eventual-progress promise.
```

#### D11

```text
Claim-to-checker decision (final): (a) invite single-use and (b) last-admin invariant are closed by construction — single atomic conditional UPDATE inside one registration transaction, and the admin-row FOR UPDATE locking transaction — so no app-level multi-step protocol or crash window remains for a model to check; the residual DB-atomicity claim is covered by real two-request concurrency tests, and the laws carry native seeded-sequence projections in the default suite. Registration policy, bootstrap, and disabled-refusal are closed finite-domain claims with exhaustive cases. No claim therefore requires the missing Quint/TLC checker; the two recorded Quint models are optional cross-checks, undelivered and INDETERMINATE until a checker exists (install: npm install -g @informalsystems/quint, or tla2tools.jar from github.com/tlaplus/tla2tools/releases via java -cp tla2tools.jar tlc2.TLC; owner: host relays install offer or human waiver). Liveness: not applicable — bounded synchronous HTTP only.
```

### Constraints

#### K1

```text
Migrations are forward-only; never edit or rename a shipped migration (database-and-models skill; existing migrations 2026_12_* stay untouched).
```

#### K2

```text
Password rule parity: registration (NewUser) and password change both validate Password with required + min_length(8); change adds confirmed. No narrower or wider rule silently adapts registration.
```

#### K3

```text
Secrets are never persisted or serialized in plaintext: users.password, remember_token, git_token_hash, llm_api_key keep #[serde(skip)]; invites store only the SHA-256 token hash; the plain invite link and the admin temp password are flashed once and never stored.
```

#### K4

```text
Upgrade compatibility: is_admin defaults false and disabled_at is nullable, so all existing create!(User) sites and factories stay valid; the migration backfills the oldest user as admin; instance_settings defaults to open registration with empty domain list so an upgraded instance behaves exactly as before until an admin changes it.
```

#### K5

```text
At least one admin always exists: no accepted sequence of admin actions may leave zero admins (guard refuses demote/disable of the last admin).
```

#### K6

```text
Every /admin route and action enforces admin authorization server-side via user.authorize(UserPolicy::admin, &()) (403 for non-admins); tests must cover 403 for non-admins and the last-admin guard. UI link visibility is never the authorization.
```

#### K7

```text
Every admin action is audited: one audit_events row in the same transaction as the action; no admin action ships without it.
```

#### K8

```text
Test budgets: default budgets apply (per-test wall time on the CI runner class, default CI suite ceiling 300 s); this feature adds only fast HTTP feature tests, no infrastructure suite and no derogation request. Session driver is database (SESSION_DRIVER=database in .env.example); the middleware disabled-check is authoritative on any driver.
```

### Reuse

sessions

database\/migrations\/2026\_12\_03\_000000\_create\_forge\_tables\.rs\:16

Reuse

```text
Framework database session store (SESSION_DRIVER=database) is reused to invalidate a disabled user's sessions by deleting rows where user_id = target; the new middleware check is the authoritative enforcement on any driver.
```

record\_journey

src\/actions\/record\_journey\.rs

CreateNew

```text
journey_events is repo-scoped (repository_id non-nullable) and emails participants; instance admin actions need an instance-level audit_events table instead — same one-row-per-action pattern, new owner, no notification fanout.
```

UserPolicy\:\:admin

src\/models\/repository\.rs\:22

CreateNew

```text
RepositoryPolicy shows the repo pattern (#[policy] block beside the model, user.authorize(...) aborts 403); a new UserPolicy beside User owns the instance-admin ability — no existing candidate owns it.
```

account\_models

src\/models\/mod\.rs

CreateNew

```text
No existing model owns instance-level settings, invites or audit (journey_events is repo-scoped); new model files instance_setting.rs, invite.rs, audit_event.rs follow the model+policy+factory convention and are exported from models/mod.rs.
```

User

src\/models\/user\.rs\:12

Extend

```text
User model gains is_admin, disabled_at and UserPolicy (admin) beside the model per repo convention (model, policy, factory in one file); existing fields, serde(skip) secrets and factory stay.
```

register

src\/http\/handlers\/auth\.rs\:62

Extend

```text
Registration handler gains the registration-mode/domain/invite policy check, first-user-admin bootstrap in a transaction, and invite consumption; login gains the disabled refusal; show_register passes mode/invite state to the page.
```

show

src\/http\/handlers\/settings\.rs\:9

Extend

```text
Settings handler gains the change-password action and the grouped-section props; existing git-token mint (flash once) and LLM/agent config actions are the pattern reused for the admin temp password and invite link.
```

Auth

src\/http\/handlers\/auth\.rs\:33

Reuse

```text
The framework Auth<User> extractor and its update_password capability (documented in laravel-rust-0.1.6 authentication.md#changing-a-password) are reused for the password change; the per-session password-hash fingerprint revokes other sessions automatically.
```

HandleInertiaRequests

src\/http\/middleware\/handle\_inertia\_requests\.rs\:6

Reuse

```text
Shared auth.user prop already serializes the whole User (secrets skipped); is_admin flows to the shell for the admin-only link with no producer change.
```

authenticate

src\/support\/git\_token\.rs\:42

Extend

```text
Token issue/hash pattern is reused for invite tokens (SHA-256 at rest, plain shown once); authenticate and authenticate_bearer gain the disabled-user refusal so git.rs:115 and api.rs:15 need no change.
```

### Impact

migration

database\/migrations\/2026\_12\_12\_000000\_account\_admin\_tables\.rs

Changed

```text
New forward-only migration file: adds users.is_admin + users.disabled_at, creates instance_settings, invites, audit_events, backfills oldest user as admin. No existing migration edited.
```

model

src\/models\/user\.rs

Changed

```text
Adds is_admin, disabled_at fields and UserPolicy::admin; secrets keep serde(skip); factory unchanged (defaults cover new columns).
```

model

src\/models\/mod\.rs

Changed

```text
Re-exports the three new models (instance_setting, invite, audit_event).
```

model

src\/models\/instance\_setting\.rs

Changed

```text
New model: singleton instance settings (registration_mode, allowed_domains) with current() and admin update; default open/empty domains.
```

model

src\/models\/invite\.rs

Changed

```text
New model: invite lifecycle (issue with hash, validate by hash, atomic consume, revoke, derived state pending/used/revoked/expired).
```

model

src\/models\/audit\_event\.rs

Changed

```text
New model: instance audit rows written in the same transaction as each admin action.
```

handler

src\/http\/handlers\/auth\.rs

Changed

```text
login refuses disabled users; show_register/register enforce registration policy + invite validation/consumption + first-user-admin bootstrap; Register page gets mode/invite props.
```

handler

src\/http\/handlers\/settings\.rs

Changed

```text
Adds change-password action (current_password + registration rules + confirmed) and grouped Settings props; existing token/llm/agent actions unchanged.
```

handler

src\/http\/handlers\/admin\.rs

Changed

```text
New handler module: /admin page (users + repositories lists, invite list, settings, audit) and admin actions (promote/demote/disable/enable/reset-password/revoke-tokens/create-invite/revoke-invite/update-settings), each authorize(UserPolicy::admin) + audit row.
```

route

src\/routes\/web\.rs

Changed

```text
Adds /admin GET + /admin/* POST actions inside the Authenticate group, /settings/password, and keeps /register public with policy enforcement in the handler.
```

support

src\/support\/git\_token\.rs

Changed

```text
authenticate/authenticate_bearer refuse disabled users (return None); issue/hash pattern reused by invite issuance in the invite model.
```

middleware

src\/http\/middleware\/ensure\_active\_account\.rs

Changed

```text
New web middleware: when the session user is disabled, invalidate session, clear remember cookie via logout, redirect to /login with message; appended to the web group after Authenticate wiring in app.rs.
```

middleware

src\/http\/middleware\/mod\.rs

Changed

```text
Exports the new middleware.
```

app

src\/app\.rs

Changed

```text
Registers the EnsureActiveAccount middleware in the web group.
```

middleware

src\/http\/middleware\/handle\_inertia\_requests\.rs

UnchangedCompatible

```text
Shared auth.user prop serializes User with secrets skipped, so is_admin reaches the shell with no change to this file.
```

page

resources\/js\/pages\/Settings\.tsx

Changed

```text
Regrouped into anchored sections (Account/security incl. change-password form, Git access tokens, Agent provider, Agent capabilities, Skills and plugins) with a section nav; stored provider/base_url/model shown as today.
```

page

resources\/js\/pages\/Admin\.tsx

Changed

```text
New Inertia page: users table (name, email, admin, disabled, created, last activity), repositories (owner, created), invites with state + create/revoke, instance settings form, audit list, one-shot flashes for invite link and temp password.
```

page

resources\/js\/pages\/Auth\/Register\.tsx

Changed

```text
Reads mode/invite props: shows registration-closed or invite-required message instead of the form, shows invalid/expired invite message, carries the invite token through the form.
```

layout

resources\/js\/layouts\/app\_layout\.tsx

Changed

```text
Adds the admin nav link rendered only when auth.user.is_admin; AuthUser type gains is_admin.
```

test

tests\/auth\.rs

Changed

```text
Existing registration/login tests keep passing (default open mode); new tests for modes, domain allowlist, invite lifecycle, disabled login, first-user admin.
```

test

tests\/settings\.rs

Changed

```text
Existing token-mint tests unchanged; adds password-change validation/revoke tests and grouped-settings props test.
```

test

tests\/admin\.rs

Changed

```text
New feature tests: 403 for non-admins on every /admin route, last-admin guard, disable/enable effects on login/session/git token, password reset, token revoke, invite create/revoke, audit rows, migration/bootstrap admin, concurrency (double invite use, racing last-admin demote).
```

### Agreement

users\-table\-schema

database\/migrations\/2026\_12\_12\_000000\_account\_admin\_tables\.rs

Producer

Migrated

```text
New forward migration adds is_admin (default false) and disabled_at (nullable): existing create!(User) sites, UserFactory and tests compile unchanged; the migration backfills MIN(id) as admin.
```

users\-table\-schema

src\/models\/user\.rs

Consumer

Migrated

```text
User model adds the two fields beside existing ones; typed columns keep compile-time checking; secrets keep serde(skip).
```

users\-table\-schema

tests\/common\/mod\.rs

Consumer

UnchangedCompatible

```text
Factory-style creates rely on column defaults; no test fixture changes needed for the new nullable/defaulted columns.
```

inertia\-auth\-user\-prop

src\/http\/middleware\/handle\_inertia\_requests\.rs

Producer

UnchangedCompatible

```text
auth.user serialization already skips secrets; is_admin serializes through, so the shell can gate the /admin link with no producer change.
```

inertia\-auth\-user\-prop

resources\/js\/layouts\/app\_layout\.tsx

Consumer

Migrated

```text
AuthUser type gains is_admin: boolean; sidebar renders the admin link only for admins.
```

git\-token\-auth

src\/support\/git\_token\.rs

Producer

Migrated

```text
authenticate/authenticate_bearer now return None for disabled users; the wire contract (Basic/Bearer -> user) is unchanged for active users.
```

git\-token\-auth

src\/http\/handlers\/git\.rs\:115

Consumer

UnchangedCompatible

```text
git.rs maps None to the 401 challenge as today; disabled users now get the same challenge as a bad token.
```

git\-token\-auth

src\/http\/handlers\/api\.rs\:15

Consumer

UnchangedCompatible

```text
api.rs bearer auth maps None to refusal as today; no change needed.
```

register\-wire

src\/http\/handlers\/auth\.rs

Producer

Migrated

```text
POST /register gains optional invite token (form field or ?invite= query) and mode-dependent refusal messages; GET /register gains mode/invite props; default open mode keeps the old wire working.
```

register\-wire

resources\/js\/pages\/Auth\/Register\.tsx

Consumer

Migrated

```text
Register page renders mode messages and carries the invite token; posts the same name/email/password fields.
```

sessions\-table

database\/migrations\/2026\_12\_03\_000000\_create\_forge\_tables\.rs\:16

Producer

UnchangedCompatible

```text
Framework-owned table; the feature only deletes rows by user_id on disable — no schema change.
```

sessions\-table

src\/http\/middleware\/ensure\_active\_account\.rs

Consumer

Migrated

```text
New middleware reads the session user each request; delete-by-user_id on disable is best-effort, the middleware check is authoritative.
```

### Not applicable

None.

### Boundaries

None.

### Observations

```text
Admin page: GET /admin renders users (name, email, is_admin, disabled, created_at, last activity from sessions) and repositories (owner, created) for admins; non-admins get 403
```

Inertia page props \+ HTTP status

```text
Does not show why a user was disabled (audit holds that); does not distinguish disabled-at times within the same second
```

```text
Registration refusal messages: closed mode shows registration-closed, invite mode without invite shows invite-required, bad domain shows domain-not-allowed, invalid/expired/revoked invite shows invite-invalid — all as inline page/flash messages with 200/redirect status, not 500
```

Page message \+ validation errors

```text
Does not distinguish revoked from expired invites in the message (both are invite-invalid by design)
```

```text
Invite link and admin temp password are flashed once and absent on reload; DB holds only SHA-256 of the invite token
```

Session flash \+ DB column

```text
Cannot distinguish a leaked link from a legitimately shared one (single-use consumption is the control)
```

```text
Disabled user: login POST refused with message; existing session gets redirect to /login and the session row is gone on next request; git/API token gets 401 challenge
```

HTTP status \+ redirect target \+ session row presence

```text
Cannot observe the disabled user's intent; observes only refusal
```

```text
Password change: wrong current password / short / unconfirmed new password produce inline field errors; success keeps the current session and revokes other sessions (next request from the old session is a guest)
```

Validation errors \+ assert\_guest on the other session cookie

```text
Does not observe the fingerprint mechanism itself, only its effect
```

```text
Audit: every admin action appends one audit_events row (actor, action, target, summary) visible on /admin
```

DB rows \+ page list

```text
Does not prove no unaudited path exists — the architectural test over handlers covers that
```

```text
Settings page shows grouped anchored sections and the stored llm_provider/llm_base_url/llm_model values
```

Inertia props \+ rendered anchors

```text
api_key value is never observable (only llm_api_key_set)
```

### Equality

invite row observations \(state\, email binding\, expiry\, revoked\, used\)

```text
Two invite records are equal when they agree on all observable fields; the derived state (pending/used/revoked/expired) is a pure function of used_at, revoked_at, expires_at vs now, so equal rows have equal states.
```

registration decision observations

```text
Two (mode, allowed_domains, invite-state, email) tuples are equal when the decision function returns the same outcome; equality of outcomes is by the decision label (allow / closed / invite-required / domain-not-allowed / invite-invalid), never by message text.
```

### Constructors

issue\_invite

issue\_invite\(email\: Option\<String\>\, expires\_at\: Timestamp\, actor\: \&User\) \-\> Result\<\(InviteUrl\, Invite\)\> — stores only SHA\-256 of the random token\, returns the plain link once

validate\_and\_consume\_invite

validate\_and\_consume\_invite\(token\_hash\, email\, tx\) \-\> Result\<Invite\, Refusal\> — atomic conditional consume inside the registration transaction\; refuses invalid\/expired\/revoked\/used\/mismatched\-email with the invite\-invalid reason

registration\_decision

registration\_decision\(mode\, allowed\_domains\, invite\: Option\<InviteState\>\, email\) \-\> RegistrationDecision — pure\; Allow \| RefuseClosed \| RefuseInviteRequired \| RefuseDomain \| RefuseInviteInvalid

ensure\_not\_last\_admin

ensure\_not\_last\_admin\(tx\, target\_user\) \-\> Result\<\(\)\, Refusal\> — locks admin rows FOR UPDATE\, refuses when target is the sole admin

bootstrap\_admin

bootstrap\_admin\(tx\, new\_user\) — promotes new\_user when count\(is\_admin\)\=0 \(fresh install first user\)

### Laws

#### L1

```text
An invite authorizes at most one registration: after any sequence of registration attempts, the number of users created through a given invite is 0 or 1, and a used, revoked, or expired invite never authorizes a registration.
```

Invariant

Domain

invite

##### Treatment

Broad

###### Generator

```text
seeded sequences of register attempts against one invite: attempt kinds {valid-first-use, reuse-after-use, revoked, expired, wrong-email-bound, unknown-token} interleaved with admin revoke/expiry, 1..40 steps
```

40 steps per sequence\, 200 sequences per run

seeded PRNG \(recorded seed replayable in the failing test\)\, fixed default seed in CI

###### Must include

```text
reuse-after-use, expired-after-expiry, revoked-then-attempt
```

n\/a

```text
shrink to the shortest sequence still producing two successful registrations (or the refusal missing); retain the shrunk seed
```

```text
DB count of users whose creation consumed the invite (used_by) is <= 1 and equals the number of successful registrations observed through the public port
```

```text
any run where two registrations succeed with one invite, or a used/revoked/expired invite succeeds
```

##### Evidence

None.

#### L2

```text
At least one admin always exists: after any sequence of admin actions (promote/demote/disable/enable), count(users.is_admin) >= 1, and any action that would leave zero admins is refused.
```

Invariant

Domain

user

##### Treatment

Broad

###### Generator

```text
seeded sequences of admin actions over a population of 1..4 users, actions {promote, demote, disable, enable}, 1..30 steps
```

30 steps per sequence\, 200 sequences per run

seeded PRNG\, recorded replayable seed

###### Must include

```text
demote-last-admin, disable-last-admin, demote-then-disable-same-admin
```

n\/a

```text
shrink to the shortest sequence reaching zero admins
```

```text
DB count of is_admin rows after each step, observed through the admin page user list and directly in DB
```

```text
any sequence ending with zero admins, or a last-admin demote/disable that succeeds
```

##### Evidence

None.

#### L3

```text
Registration decision table: valid invite allows any mode; without invite, open+domain-ok allows, open+bad-domain refuses domain, invite refuses invite-required, closed refuses closed; email-bound invite refuses mismatched email; domain allowlist applies only in open mode without invite.
```

Algebraic

Domain

instance\_setting

##### Treatment

Finite

###### Cases

```text
open+no-domains+no-invite -> allow
```

```text
open+domains+matching -> allow
```

```text
open+domains+non-matching -> refuse-domain
```

```text
invite+no-invite -> refuse-invite-required
```

```text
invite+valid-invite -> allow
```

```text
closed+no-invite -> refuse-closed
```

```text
closed+valid-invite -> allow
```

```text
any+used/revoked/expired invite -> refuse-invite-invalid
```

```text
email-bound invite + mismatched email -> refuse-invite-invalid
```

```text
email-bound invite + matching email -> allow
```

```text
closed finite domain: 3 modes x 5 invite states x 2 domain membership x 2 email match = 60 cases, exhaustively enumerated
```

##### Evidence

None.

#### L4

```text
Bootstrap admin: after the migration, exactly the MIN(id) user is admin; on a fresh install, the first registered user is admin and count(is_admin) >= 1 at all times.
```

Invariant

Infrastructure

user

##### Treatment

Finite

###### Cases

```text
migrate a DB with 3 users -> user MIN(id) is_admin, others not
```

```text
fresh install, register first user -> that user is_admin
```

```text
fresh install, register second user -> still exactly one admin
```

```text
singular observations over migration and first registrations; no broad domain
```

##### Evidence

None.

#### L5

```text
A disabled user cannot authenticate on any public port: login refuses, an existing session is invalidated on its next request, and git/API tokens are refused (401).
```

Invariant

Adapter

git\_token\_authenticate

##### Treatment

Finite

###### Cases

```text
disabled user posts /login with correct password -> refused with message, assert_guest
```

```text
disabled user reuses an old session cookie -> redirect to /login, session row deleted, next request assert_guest
```

```text
disabled user pushes with its git token -> 401 challenge
```

```text
disabled user calls API with bearer token -> refused
```

```text
re-enabled user can log in again
```

```text
finite set of public auth ports; each is an explicit case
```

##### Evidence

None.

### Refuted

```text
The allowed-domains list is enforced in every registration mode
```

```text
The request scopes enforcement to open mode; invites are admin-vouched, so enforcing domains on invite registrations would contradict P4/P5
```

```text
invite-mode registration with a valid invite whose email domain is not in the allowlist must be allowed
```

```text
The last-admin guard only needs to cover demote (disable of the last admin is safe)
```

```text
Disabling the last admin removes the only account that can re-enable it — a lockout that bypasses the demote guard
```

```text
admin disables themselves while being the sole admin -> no one can re-enable -> instance unmanageable
```

### Claims

#### C1

```text
An invite token exists in plaintext only in the one flash response; the database stores only its SHA-256
```

```text
A leaked database dump or log would expose live invite links and allow account creation in closed mode
```

invite

```text
kiln_invite_ + 32 chars from the framework random generator (256-bit)
```

issue\_invite

register handler looks the invite up by hash

```text
registering with the plain token works; registering with the stored hash fails as unknown
```

```text
Direct DB/file access outside the app is out of scope (instance operator); no deserialization path rebuilds the plaintext (SHA-256 preimage)
```

#### C2

```text
is_admin and disabled_at change only through admin-authorized handlers
```

```text
A non-admin self-promoting or a disabled user re-enabling themselves is full account/instance takeover
```

user

```text
POST /admin/users/{id}/... forms validated as authenticated + authorize(UserPolicy::admin)
```

admin action handlers in src\/http\/handlers\/admin\.rs

every \/admin route\; shell link is display\-only

```text
non-admin POST to any /admin action returns 403 and leaves the row unchanged (asserted in tests)
```

```text
Direct DB writes, foreign processes and deserialization casts are outside the app boundary — named, owned by the instance operator; the #[policy] check is the in-app gate
```

#### C3

```text
A disabled user cannot authenticate on any public port
```

```text
A disabled account still pushing to git or calling the API is an access-revocation failure
```

git\_token\_authenticate

```text
login form, session cookie, Basic/Bearer token headers
```

login handler disabled check\; EnsureActiveAccount middleware\; git\_token authenticate fns

all web routes \(middleware\)\, git\.rs\, api\.rs

```text
401 challenge / login redirect / refused login for a disabled user on each port (tests/admin.rs)
```

```text
Any future auth path must route through the same three choke points — pinned by the architectural test; the framework session guard re-loads the user from DB each request so no stale in-memory session exists
```

#### C4

```text
The instance never has zero admins through app actions
```

```text
Locking out the last admin makes the instance unmanageable
```

user

```text
admin promote/demote/disable/enable requests
```

ensure\_not\_last\_admin

admin action handlers in the transaction

```text
demote/disable of the sole admin is refused with a message and count(is_admin) stays 1
```

```text
Direct DB writes (out of app boundary); concurrent actions serialized by the admin-row FOR UPDATE lock — residue covered by the racing-demote concurrency test
```

### States

Admitted

```text
User states: active (disabled_at null), disabled (disabled_at set), admin (is_admin true) — any combination of active/disabled x admin/non-admin is representable; bootstrap guarantees >=1 admin
```

user

Admitted

```text
Registration modes open/invite/closed with allowed_domains empty or non-empty; invite rows in derived states pending/used/revoked/expired
```

instance\_setting

Excluded

```text
Zero admins after bootstrap; a used/revoked/expired invite authorizing a registration; registration without policy permission; a disabled user authenticating on any port; plaintext invite token or temp password at rest
```

user

Unknown

```text
Production session driver beyond .env.example (database assumed; EnsureActiveAccount middleware makes the check driver-independent, so the driver value does not change behavior)
```

ensure\_active\_account

### Models

Quint

docs\/feature\/account\-admin\/models\/invite\_single\_use\.qnt

##### Properties

invite\_single\_use

Invariant

```text
at most one registration succeeds per invite; used/revoked/expired invites never authorize
```

invSingleUse

docs\/feature\/account\-admin\/models\/invite\_single\_use\.qnt

##### Atoms

State

invite\_state

invite state\: pending\|used\|revoked\|expired

invites row \(used\_at\, revoked\_at\, expires\_at\)

None.

##### Assumptions

```text
Consumption is one atomic conditional update inside the registration transaction; two registrations may race
```

```text
Expiry and revocation are instantaneous state transitions
```

##### Mutants

None.

Quint

docs\/feature\/account\-admin\/models\/last\_admin\.qnt

##### Properties

at\_least\_one\_admin

Invariant

```text
count(admins) >= 1 after every action sequence
```

atLeastOneAdmin

docs\/feature\/account\-admin\/models\/last\_admin\.qnt

##### Atoms

State

admin\_count

count of users with is\_admin\=true

users table

None.

##### Assumptions

```text
Admin-flag mutations run in a transaction that locks admin rows FOR UPDATE
```

```text
Two admins may issue actions concurrently
```

##### Mutants

None.

### Closure

```text
account-admin
```

Safety

Pass

DesignedNotBuilt

```text
Excluded states (zero admins, reused invite, unpermissioned registration, disabled-user auth, plaintext token at rest) are unreachable by construction: atomic conditional consume in one transaction, admin-row-locking guard, policy decision before any write, three auth choke points, hash-only storage. Quint model for invite lifecycle and last-admin is claimed but the checker is missing on this host, so the model-side proof is INDETERMINATE; construction + finite/concurrency tests carry the runtime side.
```

##### Evidence

None.

```text
account-admin
```

Inhabitation

Pass

DesignedNotBuilt

```text
Every admitted state has a construction path from admitted input: first registration bootstraps an admin; admin actions create/promote/disable/enable; invites issue/validate/consume/revoke; settings default open. Constructors issue_invite, registration_decision, ensure_not_last_admin, bootstrap_admin recorded with signatures.
```

##### Evidence

None.

```text
account-admin
```

PublicReachability

Pass

DesignedNotBuilt

```text
Each slice has a public driving port: POST /register + GET /register, POST /login, POST /settings/password, GET+POST /admin/*, GET /settings — wired in src/routes/web.rs; git/API ports in routes/git.rs and routes/api.rs reach support::git_token. Producer-to-consumer path ends at these ports; no behavior is internal-only.
```

##### Evidence

None.

```text
account-admin
```

Liveness

Pass

DesignedNotBuilt

```text
No liveness claim: every flow is a bounded synchronous HTTP request/response (login, register, admin actions, token auth); no eventual-progress, retry or background-completion promise is made. Non-applicability reason recorded per formal-verification skill item 20.
```

##### Evidence

None.

### Risks

#### Y1

Stressor

```text
Two concurrent POST /register with the same invite token (negated assumption: consumption is race-free)
```

```text
At most one account per invite
```

```text
One registration succeeds, the other refused with invite-invalid
```

```text
Both succeed (double consumption)
```

```text
Correctness rests on the single atomic conditional UPDATE + one transaction; covered by a real two-request concurrency test in tests/admin.rs; Quint model claim INDETERMINATE (checker missing)
```

invite

#### Y2

Stressor

```text
Two admins concurrently demote/disable the last two admins (negated assumption: guard is race-free)
```

```text
count(is_admin) >= 1
```

```text
One action succeeds, the other refused once only one admin remains
```

```text
Zero admins
```

```text
Relies on the admin-row FOR UPDATE lock serializing the guard transactions; covered by a racing-demote test; Quint claim INDETERMINATE (checker missing)
```

user

#### Y3

SinglePointOfFailure

```text
Disabled-user enforcement choke points: login handler, EnsureActiveAccount middleware, git_token::authenticate/authenticate_bearer
```

```text
Disabled users cannot authenticate on any existing port
```

```text
A future auth port reusing one of the three choke points inherits the refusal
```

```text
A new auth path that loads User directly from the DB without the choke points
```

```text
Pinned by architectural test AT-1 over src/ (all token auth goes through support::git_token; web routes sit behind the middleware); session guard re-loads the user per request so no in-memory staleness
```

ensure\_active\_account

#### Y4

Bypass

```text
Direct DB writes, foreign processes, deserialization/casts, backups
```

```text
In-app invariants (admin guard, disabled refusal, hash-only tokens)
```

```text
Nothing — these are outside the app boundary
```

```text
Any claim that they are prevented
```

```text
Named and owned by the instance operator (DB access control); the app claims nothing about them
```

operator

#### Y5

Bypass

```text
Session invalidation on disable when SESSION_DRIVER is not database (row delete impossible)
```

```text
Disabled user's existing session stops working on its next request
```

```text
EnsureActiveAccount middleware refuses the request regardless of driver and invalidates the session it holds
```

```text
A disabled user keeping a working session
```

```text
None for behavior; the row-delete is best-effort cleanup only. Second stressor walk (foreign session replay, remember-me cookie replay) both end at the middleware/provider reload
```

ensure\_active\_account

#### Y6

Stressor

```text
Admin temp password or invite link interception after the one-time flash
```

```text
Secrets shown once, never at rest in plaintext
```

```text
Holder of the flash uses it once (invite) or signs in and changes it (temp password)
```

```text
Replay of the flash on a later request; plaintext in DB/logs
```

```text
Flash lives in the admin's own session; session-hijack of an admin session is out of app scope (operator); invite single-use bounds the window
```

admin

### Architectural tests

#### T1

```text
Every token-authenticated route resolves its user through support::git_token::authenticate/authenticate_bearer (the disabled-refusal choke point); no handler queries User by token hash directly
```

tests\/admin\.rs

```text
cargo test --test admin
```

#### T2

```text
Every /admin route and action calls user.authorize(UserPolicy::admin, &()) before any write; every admin action writes one audit_events row in the same transaction — checked structurally over src/http/handlers/admin.rs and src/routes/web.rs (parser-based rule, not a fixed file list beyond the law's own scope)
```

tests\/admin\.rs

```text
cargo test --test admin
```

### Contract tests

#### T3

```text
users table contract: the new forward migration adds is_admin/disabled_at with defaults and backfills MIN(id) as admin; the User model and all create!(User) sites compile against it and a fresh migrate yields exactly one admin (the oldest)
```

database\/migrations\/2026\_12\_12\_000000\_account\_admin\_tables\.rs \+ src\/models\/user\.rs

database\/migrations

src\/models \+ tests \+ database\/seeders

```text
cargo build compiles typed columns; tests/admin.rs asserts post-migrate MIN(id) admin and first-registered admin
```

tests\/admin\.rs

```text
cargo test --test admin
```

#### T4

```text
Inertia auth.user shared prop: admins see is_admin=true, non-admins false, and no secret field (password, remember_token, git_token_hash, llm_api_key) ever serializes — real producer (HandleInertiaRequests) output observed through the real consumer (shell/Admin page props)
```

src\/http\/middleware\/handle\_inertia\_requests\.rs \-\> resources\/js\/layouts\/app\_layout\.tsx

src\/http\/middleware\/handle\_inertia\_requests\.rs

resources\/js\/layouts\/app\_layout\.tsx

```text
GET / and GET /admin page props: auth.user.is_admin matches the DB flag; secrets absent from the serialized JSON
```

tests\/admin\.rs

```text
cargo test --test admin
```

## Slices

### S1

#### Targets

database\/migrations\/2026\_12\_12\_000000\_account\_admin\_tables\.rs

Create

```text
Forward-only migration: users.is_admin + users.disabled_at, backfill MIN(id) admin
```

src\/models\/user\.rs

Extend

```text
is_admin, disabled_at, UserPolicy::admin beside the model
```

src\/http\/handlers\/auth\.rs

Extend

```text
bootstrap_admin in the register transaction (first user admin when none exists)
```

tests\/admin\.rs

Create

```text
migration/bootstrap admin tests
```

tests\/admin\.rs

#### Verification

```text
cargo test --test admin bootstrap_admin
```

#### Supports

tests\/common\/mod\.rs

None.

None.

#### Public oracle

```text
Fresh DB: register user A then user B via POST /register; on a migrated DB with 3 pre-existing users, run the migration
```

```text
A is admin (first registered), B is not; after migration MIN(id) user is admin and exactly one admin exists
```

```text
Second registered user also admin, or no user admin after migration, or two admins created by bootstrap
```

##### Promises

P2

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

User

src\/models\/user\.rs\:12

Extend

```text
S1 extends the existing User model + factory; no second decider for account flags
```

register

src\/http\/handlers\/auth\.rs\:62

Extend

```text
S1 extends the register handler with the bootstrap_admin transaction
```

migrate

database\/migrations\/2026\_12\_03\_110000\_add\_git\_token\_hash\_to\_users\_table\.rs\:3

CreateNew

```text
S1 target database/migrations/2026_12_12_000000_account_admin_tables.rs is a new forward-only migration following the existing migration pattern; nothing existing owns the account-admin columns
```

basic\_header

tests\/settings\.rs\:11

CreateNew

```text
S1 target tests/admin.rs is a new test file following the existing feature-test pattern; nothing existing owns admin tests
```

migrate

database\/migrations\/2026\_12\_12\_000000\_account\_admin\_tables\.rs

CreateNew

```text
New forward-only migration for the account-admin columns/tables; follows the existing migration pattern, nothing existing owns it
```

admin

tests\/admin\.rs

CreateNew

```text
New feature-test file for admin/bootstrap behavior; nothing existing owns it
```

##### Impact

migration

database\/migrations\/2026\_12\_12\_000000\_account\_admin\_tables\.rs

Changed

```text
New file, forward-only; backfills oldest user as admin; defaults keep existing constructors valid
```

handler

src\/http\/handlers\/auth\.rs

Changed

```text
register gains bootstrap_admin transaction; no change to login/logout in S1
```

##### Agreement

users\-table\-schema

src\/models\/user\.rs

Consumer

Migrated

```text
S1's model change is the consumer side of the new columns; typed columns checked at compile time
```

##### Not applicable

architectural_tests

```text
S1 introduces no new dependency/boundary law beyond the shared AT records; the last-admin invariant law (shared) covers it; no new structural rule needed
```

contract_tests

```text
users-table-schema contract test is recorded shared (migration producer vs model/test consumers, same deployable); S1 adds no cross-deployable or persisted wire contract
```

prefactoring

```text
Per touched file: user.rs holds User+UserFactory+UserPolicy, which the repo convention (database-and-models skill) deliberately keeps in one file — one model's parts, no split; auth.rs is a resource handler module (AGENTS.md) — no move; the migration file and tests/admin.rs are new. No split-now move in this slice.
```

##### Boundaries

```text
POST /register (public) and the forward migration at boot
```

###### Driven ports

```text
users table (DB)
```

```text
handler -> model -> DB; migration runs before serving
```

###### Failures

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

None.

##### Contract tests

None.

### S2

#### Targets

src\/http\/handlers\/settings\.rs

Extend

```text
adds ChangePassword input + update_password action
```

src\/routes\/web\.rs

Extend

```text
adds POST /settings/password inside the Authenticate group
```

resources\/js\/pages\/Settings\.tsx

Extend

```text
adds the change-password form in the Account/security section with inline errors
```

tests\/settings\.rs

Extend

```text
password-change validation + other-session revocation tests
```

tests\/settings\.rs

#### Verification

```text
cargo test --test settings password
```

#### Supports

tests\/common\/mod\.rs

None.

None.

#### Public oracle

```text
Signed-in user with a second active session: POST /settings/password with wrong current password, then short password, then unconfirmed, then valid current + new + confirmation
```

```text
Each invalid attempt returns inline field errors and changes nothing; the valid attempt redirects, keeps the current session, and the second session is a guest on its next request
```

```text
Wrong current password accepted; short/unconfirmed accepted; other session still authenticated after change
```

##### Promises

P1

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

store

src\/http\/handlers\/settings\.rs\:39

Extend

```text
S2 extends the settings handler module; Auth::update_password (framework) is the single writer of the new hash
```

password

src\/http\/handlers\/auth\.rs\:59

Reuse

```text
ChangePassword reuses the registration rule required+min_length(8) on Password (NewUser.password), plus confirmed — password-strength parity constraint
```

routes

src\/routes\/web\.rs\:12

Extend

```text
S2 adds one POST route to the existing web router
```

Settings

resources\/js\/pages\/Settings\.tsx\:21

Extend

```text
S2 extends the existing Settings page component with the change-password form
```

basic\_header

tests\/settings\.rs\:11

Extend

```text
S2 extends the existing settings feature tests
```

##### Impact

handler

src\/http\/handlers\/settings\.rs

Changed

```text
adds one input struct + one handler; existing show/store/store_llm/store_agents untouched
```

route

src\/routes\/web\.rs

Changed

```text
one new POST route
```

##### Agreement

password\-validation\-rules

src\/http\/handlers\/auth\.rs

Consumer

UnchangedCompatible

```text
S2 consumes the registration rule set unchanged (required+min_length(8)); the shared constraint pins parity so the producer (NewUser) is not narrowed or widened
```

password\-validation\-rules

src\/http\/handlers\/settings\.rs

Producer

Migrated

```text
ChangePassword declares the same rules plus current_password + confirmed; inline errors flow through the existing Inertia error bag
```

##### Not applicable

prefactoring

```text
Per touched file: settings.rs is a resource handler module (AGENTS.md convention, inputs+handlers together) — no split; Settings.tsx holds one default-export component — one type, no move; web.rs is route wiring — procedural, no move; tests/settings.rs is a test module — no move. Nothing to split in this slice.
```

architectural_tests

```text
No new boundary law: S2 reuses the Authenticate middleware group and the framework fingerprint; covered by shared AT records only if a new auth port appeared — none does
```

contract_tests

```text
password wire fields are same-deployable form fields covered by the primary oracle (tests/settings.rs); no persisted/wire contract outlives the producer
```

##### Boundaries

```text
POST /settings/password (authenticated web)
```

###### Driven ports

```text
users.password (DB) + framework session fingerprint
```

```text
handler -> Auth::update_password -> DB; other sessions invalidated via stored fingerprint
```

###### Failures

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

None.

##### Contract tests

None.

### S3

#### Targets

src\/models\/instance\_setting\.rs

Create

```text
singleton settings model: registration_mode + allowed_domains, current() default open/empty
```

src\/models\/mod\.rs

Extend

```text
export InstanceSetting
```

src\/http\/handlers\/auth\.rs

Extend

```text
show_register/register enforce registration_decision with clear messages; admin settings update lands in S5
```

resources\/js\/pages\/Auth\/Register\.tsx

Extend

```text
mode messages (closed/invite-required/domain) replace the form
```

tests\/auth\.rs

Extend

```text
mode + domain allowlist tests; existing open-mode tests unchanged
```

tests\/auth\.rs

#### Verification

```text
cargo test --test auth registration
```

#### Supports

tests\/common\/mod\.rs

None.

None.

#### Public oracle

```text
Set mode closed, then invite, then open with allowed_domains=[example.com]; POST /register without invite in each mode, plus open mode with a non-listed domain and a listed domain
```

```text
closed -> registration-closed message; invite without invite -> invite-required; open with bad domain -> domain-not-allowed; open with good domain -> account created; admins can still reach invite creation (S4/S5) in closed mode
```

```text
Closed mode accepts a registration; bad domain accepted; good domain refused; messages missing
```

##### Promises

P4

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

registration\_decision

src\/http\/handlers\/auth\.rs

CreateNew

```text
No existing code decides registration permission; the pure decision constructor is new and owned by the auth handler + InstanceSetting model
```

instance\_setting

src\/models\/instance\_setting\.rs

CreateNew

```text
No existing owner of instance-level settings (config files are not admin-editable at runtime); new singleton model
```

Register

resources\/js\/pages\/Auth\/Register\.tsx\:5

Extend

```text
S3 extends the existing Register page with mode/invite messages
```

users\_register\_and\_land\_on\_the\_dashboard

tests\/auth\.rs\:7

Extend

```text
S3 extends the existing auth feature tests; default open mode keeps them valid
```

User

src\/models\/user\.rs\:12

CreateNew

```text
S3 target src/models/instance_setting.rs is a new model; no existing model owns instance-level settings (checked journey_event/repository/user), so it is created new following the model convention
```

##### Impact

handler

src\/http\/handlers\/auth\.rs

Changed

```text
register/show_register gain the policy check; refusal paths return messages, not 500
```

page

resources\/js\/pages\/Auth\/Register\.tsx

Changed

```text
renders mode/invite props and messages
```

##### Agreement

register\-wire

src\/http\/handlers\/auth\.rs

Producer

Migrated

```text
S3 extends the register wire with mode-dependent refusals; default open keeps the existing tests' wire valid
```

register\-wire

resources\/js\/pages\/Auth\/Register\.tsx

Consumer

Migrated

```text
Register page consumes the new mode props; posts unchanged fields
```

##### Not applicable

architectural_tests

```text
No new boundary law; registration policy is a pure function covered by the Finite law (shared)
```

contract_tests

```text
register wire is same-deployable, covered by the primary oracle (tests/auth.rs); instance_settings is a new single-producer/single-consumer table in one deployable
```

prefactoring

```text
Per touched file: instance_setting.rs is a new single-model file (convention); mod.rs is one export line; auth.rs and Register.tsx are convention-shaped handler module / single-component page; tests/auth.rs is a test module — no touched file holds several independent types, nothing splits
```

##### Boundaries

```text
GET /register + POST /register (public)
```

###### Driven ports

```text
instance_settings (DB) + users (DB)
```

```text
auth handler -> registration_decision (pure) -> InstanceSetting model -> DB; depends on S1 (admin exists to edit settings)
```

###### Failures

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

None.

##### Contract tests

None.

### S4

#### Targets

src\/models\/invite\.rs

Create

```text
Invite model: issue (hash at rest, link once), validate by hash, atomic consume, revoke, derived state
```

src\/http\/handlers\/admin\.rs

Create

```text
invite create (flash link once) + revoke + list with state, admin-authorized + audited
```

src\/http\/handlers\/auth\.rs

Extend

```text
register validates ?invite= via hash, consumes in-transaction, clear invalid/expired message
```

src\/routes\/web\.rs

Extend

```text
adds /admin/invites routes
```

resources\/js\/pages\/Admin\.tsx

Create

```text
invite list with used/expired/revoked state, create form, one-shot link flash
```

resources\/js\/pages\/Auth\/Register\.tsx

Extend

```text
carries invite token, shows invalid/expired message
```

tests\/admin\.rs

Create

```text
invite lifecycle + single-use concurrency tests
```

tests\/auth\.rs

Extend

```text
register-with-invite tests
```

tests\/admin\.rs

#### Verification

```text
cargo test --test admin invite
cargo test --test auth invite
```

#### Supports

tests\/auth\.rs

tests\/common\/mod\.rs

None.

None.

#### Public oracle

```text
Admin creates an email-bound invite (expiry 1h) and sees the link once; register with a wrong token, an expired invite, a revoked invite, a mismatched email, then the valid link twice (two accounts), and once in closed mode
```

```text
Link shown exactly once; wrong/expired/revoked/mismatched -> clear invite-invalid message; first valid use creates the account and consumes the invite; second valid use refused; valid invite works in closed mode
```

```text
Second use of a consumed invite succeeds; expired/revoked invite works; link shown again on reload; closed mode blocks a valid invite
```

##### Promises

P5

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

issue

src\/support\/git\_token\.rs\:13

Reuse

```text
Invite issuance reuses the issue/hash pattern (random token, SHA-256 at rest, plain shown once via flash)
```

routes

src\/routes\/web\.rs\:12

Extend

```text
S4 adds /admin/invites routes to the existing web router
```

Register

resources\/js\/pages\/Auth\/Register\.tsx\:5

Extend

```text
S4 extends the Register page to carry the invite token and show invite-invalid messages
```

users\_register\_and\_land\_on\_the\_dashboard

tests\/auth\.rs\:7

Extend

```text
S4 adds register-with-invite cases to the existing auth tests
```

issue

src\/support\/git\_token\.rs\:13

CreateNew

```text
S4 target src/models/invite.rs is a new model; the git-token issue/hash pattern is the consulted owner for hash-at-rest tokens, but no existing owner decides invite lifecycle, so the model is created new
```

store

src\/http\/handlers\/members\.rs\:17

CreateNew

```text
S4 target src/http/handlers/admin.rs is a new resource handler module; members.rs is the consulted handler pattern, no existing owner decides admin actions
```

Settings

resources\/js\/pages\/Settings\.tsx\:21

CreateNew

```text
S4 target resources/js/pages/Admin.tsx is a new Inertia page; the Settings page is the consulted listing-page pattern
```

users\_register\_and\_land\_on\_the\_dashboard

tests\/auth\.rs\:7

CreateNew

```text
S4 target tests/admin.rs is a new feature-test file following the existing test pattern
```

invite

src\/models\/invite\.rs

CreateNew

```text
New invite model owning the invite lifecycle; no existing owner decides it
```

admin

src\/http\/handlers\/admin\.rs

CreateNew

```text
New admin resource handler module; no existing owner decides admin actions
```

Admin

resources\/js\/pages\/Admin\.tsx

CreateNew

```text
New Admin Inertia page; Settings.tsx is the consulted listing pattern but owns a different page
```

admin

tests\/admin\.rs

CreateNew

```text
New admin/invite feature-test file
```

##### Impact

model

src\/models\/invite\.rs

Changed

```text
new table-backed model; consumes the invites migration from S1's migration file
```

handler

src\/http\/handlers\/auth\.rs

Changed

```text
register gains invite validation/consumption in the registration transaction
```

##### Agreement

register\-wire

src\/http\/handlers\/auth\.rs

Producer

Migrated

```text
adds the invite token field/query param to the register wire
```

invite\-url\-format

resources\/js\/pages\/Auth\/Register\.tsx

Consumer

Migrated

```text
/register?invite=kiln_invite_... is the consumer of the flashed link format
```

##### Not applicable

architectural_tests

```text
Invite consume path is covered by shared AT-2 (admin routes authorized+audited); no new structural law
```

contract_tests

```text
invite link format is same-deployable (flash -> register page), covered by the primary oracle; invites table is single-deployable persisted state covered by the shared users/invites contract test pattern via tests/admin.rs
```

prefactoring

```text
invite.rs and admin.rs are new single-purpose files; auth.rs, web.rs, Register.tsx, tests are convention-shaped — no touched file holds several independent types needing a split
```

##### Boundaries

```text
POST /admin/invites + /admin/invites/{id}/revoke (admin) and GET+POST /register?invite= (public)
```

###### Driven ports

```text
invites table (DB) + users (DB), in one registration transaction
```

```text
admin handler -> Invite model (issue/revoke); register handler -> validate_and_consume_invite in the same transaction as user creation; depends on S3 (modes/settings)
```

###### Failures

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

None.

##### Contract tests

None.

### S5

#### Targets

src\/http\/handlers\/admin\.rs

Create

```text
admin page + all admin actions (promote/demote/disable/enable/reset-password/revoke-tokens, invite create/revoke, settings update), each authorized + audited
```

src\/routes\/web\.rs

Extend

```text
adds /admin routes in the Authenticate group
```

resources\/js\/pages\/Admin\.tsx

Create

```text
users/repos/invites/settings/audit UI with one-shot flashes
```

resources\/js\/layouts\/app\_layout\.tsx

Extend

```text
admin link for admins only (auth.user.is_admin)
```

src\/models\/audit\_event\.rs

Create

```text
instance audit model
```

src\/models\/user\.rs

Extend

```text
UserPolicy::admin (S1 target extended with the policy used here)
```

src\/support\/git\_token\.rs

Extend

```text
authenticate fns refuse disabled users (token choke point)
```

src\/http\/middleware\/ensure\_active\_account\.rs

Create

```text
session choke point for disabled users
```

src\/http\/middleware\/mod\.rs

Extend

```text
export middleware
```

src\/app\.rs

Extend

```text
register middleware in web group
```

src\/http\/handlers\/auth\.rs

Extend

```text
login refuses disabled users
```

tests\/admin\.rs

Create

```text
403 for non-admins, last-admin guard, disable effects on login/session/token, reset, revoke, audit, concurrency
```

tests\/admin\.rs

#### Verification

```text
cargo test --test admin
```

#### Supports

tests\/common\/mod\.rs

tests\/settings\.rs

None.

None.

#### Public oracle

```text
As non-admin: GET+POST every /admin route. As admin: list page; promote/demote with last-admin guard (demote sole admin refused); disable a user then try its login, old session, and git token; enable again; reset password (temp shown once); revoke git token; update settings
```

```text
Non-admin gets 403 on every route with no state change; admin sees users+repos+invites+audit; last-admin demote/disable refused; disabled user refused on all three ports; temp password shown once and works; revoked token gets 401; every action appends one audit row
```

```text
Non-admin action succeeds (403 missing); last admin demoted/disabled; disabled user still authenticates anywhere; action without audit row; temp password shown twice
```

##### Promises

P3

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

sessions

database\/migrations\/2026\_12\_03\_000000\_create\_forge\_tables\.rs\:16

Reuse

```text
disable deletes sessions rows by user_id (best effort); EnsureActiveAccount middleware is the authoritative check
```

RepositoryPolicy

src\/models\/repository\.rs\:30

Reuse

```text
The #[policy] + user.authorize pattern (403 on deny) is reused as UserPolicy::admin for instance admin
```

routes

src\/routes\/web\.rs\:12

Extend

```text
S5 adds /admin routes to the existing web router inside the Authenticate group
```

AppLayout

resources\/js\/layouts\/app\_layout\.tsx\:11

Extend

```text
S5 extends the app shell with the admin-only nav link
```

HandleInertiaRequests

src\/http\/middleware\/mod\.rs\:3

Extend

```text
S5 exports the new EnsureActiveAccount middleware from the middleware module
```

configure

src\/app\.rs\:9

Extend

```text
S5 registers EnsureActiveAccount in the web middleware group at app configuration
```

store

src\/http\/handlers\/members\.rs\:17

CreateNew

```text
S5 target src/http/handlers/admin.rs is a new resource handler module; no existing owner decides admin actions
```

Settings

resources\/js\/pages\/Settings\.tsx\:21

CreateNew

```text
S5 target resources/js/pages/Admin.tsx is a new Inertia page following the Settings listing pattern
```

JourneyEvent

src\/models\/journey\_event\.rs\:9

CreateNew

```text
S5 target src/models/audit_event.rs is a new model; journey_event is the consulted append-only-event pattern but is repo-scoped, so the instance-level audit model is created new
```

HandleInertiaRequests

src\/http\/middleware\/handle\_inertia\_requests\.rs\:6

CreateNew

```text
S5 target src/http/middleware/ensure_active_account.rs is a new middleware following the existing middleware pattern; no existing middleware checks account state
```

basic\_header

tests\/settings\.rs\:11

CreateNew

```text
S5 target tests/admin.rs is a new feature-test file following the existing test pattern
```

admin

src\/http\/handlers\/admin\.rs

CreateNew

```text
New admin resource handler module owning all /admin actions
```

Admin

resources\/js\/pages\/Admin\.tsx

CreateNew

```text
New Admin Inertia page
```

AuditEvent

src\/models\/audit\_event\.rs

CreateNew

```text
New instance audit model; journey_event is repo-scoped so it cannot own instance audit
```

EnsureActiveAccount

src\/http\/middleware\/ensure\_active\_account\.rs

CreateNew

```text
New middleware; no existing middleware checks account state
```

admin

tests\/admin\.rs

CreateNew

```text
New admin feature-test file
```

##### Impact

handler

src\/http\/handlers\/admin\.rs

Changed

```text
new module owning all admin actions; each action one transaction incl. audit row
```

support

src\/support\/git\_token\.rs

Changed

```text
disabled refusal inside authenticate fns; git.rs/api.rs consumers unchanged
```

middleware

src\/http\/middleware\/ensure\_active\_account\.rs

Changed

```text
new choke point middleware; app.rs wiring changed
```

##### Agreement

admin\-routes

src\/routes\/web\.rs

Producer

Migrated

```text
new /admin/* routes all inside Authenticate group and admin-authorized in handlers
```

git\-token\-auth

src\/support\/git\_token\.rs

Producer

Migrated

```text
producer adds disabled refusal; consumers git.rs/api.rs unchanged (None -> 401 as today)
```

inertia\-auth\-user\-prop

resources\/js\/layouts\/app\_layout\.tsx

Consumer

Migrated

```text
AuthUser gains is_admin for the admin link
```

##### Not applicable

contract_tests

```text
admin wire (form posts -> redirects) is same-deployable and covered by the primary oracle tests/admin.rs; git-token-auth contract change is recorded shared with consumers UnchangedCompatible
```

prefactoring

```text
admin.rs, Admin.tsx, audit_event.rs, ensure_active_account.rs are new single-purpose files; web.rs/app.rs/mod.rs are wiring; user.rs keeps model+policy+factory per convention; git_token.rs adds one guard to existing fns — no touched file needs a split-now move
```

##### Boundaries

```text
GET /admin + POST /admin/users/{user}/... + /admin/invites + /admin/settings (all inside Authenticate, admin-authorized)
```

###### Driven ports

```text
users, repositories, invites, instance_settings, audit_events, sessions tables (DB)
```

```text
admin handler -> UserPolicy::admin authorize -> model actions in one transaction -> audit_events; depends on S1 (admin role)
```

###### Failures

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

###### T5

```text
Every /admin action authorizes via UserPolicy::admin and writes one audit_events row in the same transaction (shared AT-2 covers this law over admin.rs + web.rs)
```

tests\/admin\.rs

```text
cargo test --test admin
```

##### Contract tests

None.

### S6

#### Targets

resources\/js\/pages\/Settings\.tsx

Extend

```text
regroups into anchored sections (account-security, git-token, agent-provider, agent-capabilities, skills-plugins) with a section nav; adds the change-password form from S2
```

src\/http\/handlers\/settings\.rs

Extend

```text
show passes the same stored values, now consumed per section; no new data
```

tests\/settings\.rs

Extend

```text
asserts grouped sections/anchors and stored provider/base_url/model props
```

tests\/settings\.rs

#### Verification

```text
cargo test --test settings settings_page
```

#### Supports

tests\/common\/mod\.rs

None.

None.

#### Public oracle

```text
Sign in with stored llm_provider/base_url/model and a minted git token, GET /settings
```

```text
Page renders five anchored sections (Account/security, Git access tokens, Agent provider, Agent capabilities, Skills and plugins) with a section nav; stored provider, base URL and model values are shown; api_key never shown (only llm_api_key_set)
```

```text
Sections missing or unanchored; stored provider/base_url/model not displayed; api_key value exposed
```

##### Promises

P6

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

show

src\/http\/handlers\/settings\.rs\:9

Reuse

```text
S6 reuses the existing settings show props (llm_provider, llm_base_url, llm_model, llm_api_key_set, git token state, agent config); no new stored values
```

Settings

resources\/js\/pages\/Settings\.tsx\:21

Extend

```text
S6 regroups the existing Settings page into anchored sections
```

basic\_header

tests\/settings\.rs\:11

Extend

```text
S6 extends the settings tests with grouped-section/props assertions
```

##### Impact

page

resources\/js\/pages\/Settings\.tsx

Changed

```text
layout regroup + anchors + nav only; forms and actions unchanged
```

##### Agreement

settings\-page\-props

src\/http\/handlers\/settings\.rs

Producer

UnchangedCompatible

```text
props contract unchanged; the page consumes the same keys, regrouped
```

settings\-page\-props

resources\/js\/pages\/Settings\.tsx

Consumer

Migrated

```text
page reorganized around the same props
```

##### Not applicable

prefactoring

```text
Settings.tsx holds one default-export page component — one type, no move; settings.rs is the convention-shaped handler module; tests/settings.rs test module — nothing splits
```

architectural_tests

```text
Presentation-only regrouping; no dependency/boundary law touched
```

contract_tests

```text
settings page props are same-deployable, covered by the primary oracle; no wire/persisted contract changes
```

##### Boundaries

```text
GET /settings (authenticated web)
```

###### Driven ports

```text
users row (read-only for display: provider/base_url/model/api_key_set)
```

```text
settings::show -> User row -> Inertia Settings page; depends on S2 (password form lives in the Account/security section)
```

###### Failures

None.

##### Observations

None.

##### Equality

None.

##### Constructors

None.

##### Laws

None.

##### Refuted

None.

##### Claims

None.

##### States

None.

##### Models

None.

##### Closure

None.

##### Risks

None.

##### Architectural tests

None.

##### Contract tests

None.

## ADRs

- 001 Instance admin role\, bootstrap\, and last\-admin guard — Proposed
- 002 Registration control modes\, domain allowlist\, and invite semantics — Proposed
- 003 Disabled\-account enforcement and instance audit — Proposed
