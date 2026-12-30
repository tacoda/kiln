# Architecture brief: git\-source\-credentials

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Credential store: new git_source_credentials table (id, user_id FK cascade_on_delete, host, token text, timestamps, unique(user_id, host)) with model src/models/git_source_credential.rs; token is Encrypted<String> with #[serde(skip)] so it never serializes; the Settings page lists hosts only.
```

#### D2

```text
Credential delivery: per-invocation git credential helper via git -c credential.helper= -c credential.helper=<sh script that reads protocol/host lines from stdin and answers username/password only on exact normalized host match>; token reaches git only through the child process env (KILN_GIT_SOURCE_TOKEN), reusing the sync_mirror.rs:48-59 pattern; all import/install git processes are built through support::shell() (src/support/shell.rs) so no ambient env leaks; the token is never in argv.
```

#### D3

```text
Host matching: a stored credential is attached iff the URL scheme is exactly https and the normalized host (trim, lowercase, strip one trailing dot; optional :port kept as part of the key; no scheme, userinfo or path allowed in a stored host) equals a stored host exactly; http/file/git@/ssh URLs never receive credentials and URLs with embedded user:pass@ are rejected at validation.
```

#### D4

```text
Import flow: validate the URL (http/https only, no userinfo), clone --bare into a temp dir storage imports/{repository_id}.tmp with the credential env when the host matches, then rename into repository_dir; any failure removes the temp dir, the final dir and the repository row, and returns a sanitized refusal (URL without credentials, git output with token and private-IP substrings scrubbed).
```

#### D5

```text
Skill/plugin install: https git URLs get the same credential env; after clone or copy, canonicalize the install dir and require it under the configured agent-skills/agent-plugins base with no symlink component; on any failure remove the dir and leave agent_config unchanged; the source URL is never logged with credentials.
```

#### D6

```text
UI: a new Git source credentials section in Settings (list hosts, add/replace token per host, delete) posting to new /settings/git-source-credentials routes with inline errors (#2/#6 patterns); Repositories/New receives a git_source_hosts prop (host names only) and hints inline when the typed import URL host has a stored credential.
```

#### D7

```text
Real-git tests: import is exercised against a real local git repository via a file:// URL (real git binary, no process::fake), plus a credential-helper check using a fake helper CLI that records stdin/argv/env to prove the token arrives via env and never via argv.
```

#### D8

```text
Formal verification: no claim requires a model checker - import/install are single-actor linear request sequences whose failure branches are closed by construction (temp-then-move, cleanup, host-gated helper) and covered by feature tests; no shared mutable state across actors, no retry protocol, no eventual-progress promise (bounded synchronous HTTP), so liveness is non-applicable. quint and tla2tools.jar are absent on this host; had a model been required its claims would be INDETERMINATE (install: npm install -g @informalsystems/quint, or tla2tools.jar from github.com/tlaplus/tla2tools/releases run via java -cp tla2tools.jar tlc2.TLC).
```

### Constraints

#### K1

```text
K1 (P2): tokens never appear in process argv, logs, errors, Inertia props, or plaintext database columns.
```
Governed slices: S1, S2, S3, S4

#### K2

```text
K2: import/install source URLs are http(s) only; URLs with embedded user:pass@ credentials are rejected at validation; stored credentials are attached only to https URLs.
```
Governed slices: S2, S3, S4

#### K3

```text
K3: host matching is exact and case-insensitive after normalization (trim, lowercase, strip one trailing dot); non-matching hosts receive no credential.
```
Governed slices: S1, S2, S3, S4

#### K4

```text
K4: tokens are stored via laravel Encrypted<String> (APP_KEY) at rest and marked #[serde(skip)]; pages and props send back hosts only, never values.
```
Governed slices: S1

#### K5

```text
K5: per-repository mirror tokens (src/models/mirror.rs) stay repo-admin managed; this feature does not change them.
```
Governed slices: S2

#### K6

```text
K6: installed skill/plugin paths must stay under the configured storage directory; symlinked dirs or escaping paths are rejected.
```
Governed slices: S3

#### K7

```text
K7 (P3): a failed import or install leaves no repository row and no directory behind.
```
Governed slices: S2, S3

#### K8

```text
K8: errors never leak tokens or private-IP metadata; git output and URLs are sanitized before entering a refusal message.
```
Governed slices: S2, S3, S4

#### K9

```text
K9 (out of scope): no SSH keys/host aliases, no GitHub App/OAuth flows, no automatic credential refresh or expiry.
```

#### K10

```text
K10 (P4): standard checks pass: cargo fmt, cargo clippy --all-targets, cargo test, npm run types:check, npm run check, npm run build.
```
Governed slices: S4

#### K11

```text
K11: public URLs (no stored credential for the host) behave exactly as today; no credential env is attached.
```
Governed slices: S2, S3

### Reuse

None.

### Impact

None.

### Agreement

per\-repository mirror token \(mirrors\.token Encrypted\, clean\_url\, credential\_user\)

src\/models\/mirror\.rs\:26\,62\-75 \+ src\/workflows\/sync\_mirror\.rs\:48\-59

Producer

UnchangedCompatible

```text
K5: mirror tokens stay repo-admin managed; this feature adds per-user source credentials only and does not touch the mirror contract
```

per\-repository mirror token consumption by the mirror sync push

src\/workflows\/sync\_mirror\.rs\:48\-66

Consumer

UnchangedCompatible

```text
K5: sync_mirror keeps its own KILN_MIRROR_* env helper; source credentials are a separate per-user channel and never feed mirror pushes
```

### Not applicable

None.

### Boundaries

```text
web driving ports inside the Authenticate group: POST /settings/git-source-credentials(+/delete), GET /settings, POST /repositories with import_url, GET /repositories/new, POST /settings/agent-skills, POST /settings/agent-plugins
```

#### Driven ports

```text
git_source_credentials and repositories tables plus users.agent_config via the models
```

```text
git child processes (clone/push) built through support::shell plus the per-invocation credential helper
```

```text
filesystem under storage (repos/, imports/, agent-skills/, agent-plugins/) with containment checks
```

```text
handlers/actions -> support::git_source (validation, credential env, sanitize, containment) -> Process/DB/FS; Inertia pages consume host-only props; the git child and the DB never depend on handlers
```

#### Failures

##### B1

```text
clone fails (bad credentials, unreachable host, non-zero exit)
```

Refusal

```text
409 refusal with sanitized message; repository row, temp dir and final dir all removed (asserted: no row, no new dirs)
```

##### B2

```text
no stored credential for the URL host and the remote requires auth
```

Refusal

```text
refusal names the host and points to Settings git source credentials; no token anywhere; cleanup as above
```

##### B3

```text
credential helper is asked for a host that does not match the stored host (redirect)
```

Refusal

```text
helper answers nothing; git fails; sanitized refusal; no credential sent to the other host (refuted R4)
```

##### B4

```text
install dir escapes the configured base or contains a symlink component
```

Refusal

```text
422 refusal; dir removed; users.agent_config unchanged
```

##### B5

```text
source URL has embedded user:pass@ or a non-http(s) scheme
```

Refusal

```text
422 validation error before any network call; no credential attached; no clone attempted
```

### Observations

```text
Settings page and Repositories/New credential props: JSON list of host strings (git_source_hosts) plus per-host set flags
```

Inertia props JSON

```text
token values (none are sent by construction)
```

```text
Import/install refusal: HTTP 409/422 plus Inertia inline error with the sanitized message
```

status \+ error string

```text
which credential was tried or its value; whether a stored credential existed (message names the host only)
```

```text
Child git process argv, captured via process::fake invocation args in tests or /proc/<pid>/cmdline in a live probe
```

argv string list

```text
the child env; the token is asserted absent by substring search
```

```text
Credential helper stdin (protocol/host lines git sends) and stdout, recorded by a fake helper CLI in tests
```

helper transcript

```text
anything beyond whether the helper answered for the requested host
```

### Equality

host observations \(stored host list\, URL host matching\)

```text
two hosts are the same credential key iff normalize_host(a) == normalize_host(b) (trim, lowercase, strip one trailing dot, keep optional :port); URL matching applies the same normalization to the URL host
```

credential row observations \(user\, host list\, encrypted round\-trip\)

```text
two rows for the same user and normalized host are the same credential; token bytes are not a public observation and equality never compares them
```

### Constructors

normalize\_host

fn normalize\_host\(host\: \&str\) \-\> Result\<String\, Refusal\> — trims\, lowercases\, strips one trailing dot\, keeps optional \:port\; refuses empty\, scheme\, userinfo\, path\, slash\, whitespace or control characters

GitSourceCredential\:\:store

async fn store\(user\: \&User\, host\: \&str\, token\: \&str\) \-\> laravel\:\:Result\<GitSourceCredential\> — normalize\_host validates\, upserts per \(user\_id\, normalized host\)\, stores token as Encrypted\<String\>\; a refusal leaves the prior row intact

git\_source\:\:credential\_env

fn credential\_env\(user\: \&User\, url\: \&str\) \-\> Option\<\(\&\'static str\, String\)\> — parses the URL and returns the KILN\_GIT\_SOURCE\_TOKEN env pair only when scheme is https and the normalized URL host exactly matches a stored host

git\_source\:\:sanitize\_error

fn sanitize\_error\(url\: \&str\, output\: \&str\) \-\> String — removes token substrings \(raw and percent\-encoded\)\, userinfo\, and private\/link\-local IPv4 literals from git output and returns the URL host only

git\_source\:\:credential\_helper\_args

fn credential\_helper\_args\(\) \-\> \[\&\'static str\; 4\] — the two \-c credential\.helper arguments \(empty first to clear machine config\, then the sh helper reading stdin and answering only on exact host match\)

### Laws

#### L1

```text
L1: credential_env attaches a stored credential to a git invocation iff the URL scheme is https and the normalized host exactly matches a stored host; every other URL gets no credential env
```

Invariant

Adapter

git\_source

##### Treatment

Broad

###### Generator

```text
URLs built as scheme in {http, https, file, git, ssh} x host from generated host strings (case variants, trailing dot, optional port, userinfo prefix) x path segments
```

10000 urls per run

own xorshift64 PRNG\; seed recorded in the failing test and replayable\; fixed default seed in CI

###### Must include

```text
https://GitHub.COM/o/r
```

```text
https://user:pw@github.com/o/r
```

```text
http://github.com/o/r
```

```text
file:///tmp/repo
```

n\/a \(flat product domain\)

```text
drop the path, then shorten the host, then reduce to scheme-only
```

```text
fake credential helper transcript records whether it answered for the requested host; argv inspection shows no token
```

```text
credential attached to a non-https URL or a non-matching host, or withheld for an exact https match
```

##### Evidence

None.

#### L2

```text
L2: sanitize_error output contains no occurrence of the token (raw or percent-encoded) and no private/link-local IPv4 literal
```

Invariant

Adapter

git\_source

##### Treatment

Broad

###### Generator

```text
token strings (8-64 chars from a token alphabet) x git output strings containing the token at random positions plus IPv4 literals including 10/8, 172.16/12, 192.168/16, 127/8, 169.254/16
```

5000 pairs per run

own seeded PRNG\; recorded replayable seed\; fixed CI seed

###### Must include

```text
token at start of output
```

```text
token in the middle of a fatal: line
```

```text
percent-encoded token in a URL echo
```

```text
private IP 192.168.1.10 in output
```

n\/a

```text
shorten the output around the first leak
```

```text
plain substring and percent-decode search over the sanitized string, independent of the sanitizer
```

```text
token or private IP present in the sanitized output
```

##### Evidence

None.

#### L3

```text
L3: the encrypted token round-trips: reloading the row from the database and dereferencing it yields the original token
```

RoundTrip

Domain

git\_source\_credential

##### Treatment

Broad

###### Generator

```text
token strings 1..255 chars from the printable ASCII alphabet
```

2000 tokens per run

own seeded PRNG\; recorded replayable seed

###### Must include

```text
kiln_-prefixed 32-char token
```

```text
token containing quotes, backslashes and percent signs
```

n\/a

```text
shorten the token
```

```text
fresh model query from the DB, not the in-memory value
```

```text
round-trip mismatch or plaintext stored in the column
```

##### Evidence

None.

#### L4

```text
L4: normalize_host is idempotent, and host match(a, b) holds iff normalize_host(a) == normalize_host(b)
```

Algebraic

Domain

git\_source\_credential

##### Treatment

Broad

###### Generator

```text
host strings from labels, digits, hyphens, dots, uppercase variants, trailing dots, optional ports
```

10000 hosts per run

own seeded PRNG\; recorded replayable seed

###### Must include

```text
GitHub.COM
```

```text
github.com.
```

```text
github.com:8443
```

n\/a

```text
shorten label by label
```

```text
the stored-host list and credential_env decisions, not string internals
```

```text
case variants or trailing dots treated as different, or distinct hosts treated as equal
```

##### Evidence

None.

#### L5

```text
L5: the canonicalized install dir is under the configured agent-skills/agent-plugins base and contains no symlink component, for every accepted name and source
```

Invariant

Adapter

install\_actions

##### Treatment

Broad

###### Generator

```text
names from [A-Za-z0-9_-] plus crafted cases: dotdot segments, symlinked dir, symlink inside the tree
```

2000 names per run

own seeded PRNG\; recorded replayable seed

###### Must include

```text
name with .. segment
```

```text
dir replaced by a symlink to /etc
```

n\/a

```text
shorten the name
```

```text
std canonicalize plus per-component symlink check on the real filesystem
```

```text
canonical path escapes the base or any component is a symlink
```

##### Evidence

None.

### Refuted

```text
Embedding the token in the clone URL keeps it out of process listings and logs
```

```text
the URL is process argv, visible via /proc cmdline, and git echoes it in fatal: error messages
```

```text
git clone https://user:secret@github.com/o/r shows secret in ps output and in the authentication-failed error
```

```text
Cloning directly into the final repository directory leaves no partial state when the process is killed
```

```text
SIGKILL mid-clone leaves a partial bare repo at the final path with no cleanup running
```

```text
kill -9 the git clone after it created the target dir: storage repos/{id}.git exists as a partial clone with the row still present
```

```text
A machine-global credential helper such as git config credential.helper=store is safe for per-user tokens
```

```text
store writes plaintext credentials to a shared ~/.git-credentials file and any local repo can trigger a lookup
```

```text
a second local user reads ~/.git-credentials and obtains the token
```

```text
git never sends credentials to a host other than the one in the clone URL
```

```text
on redirects git re-asks the helper per requested host, so a helper that answers unconditionally leaks the token to the redirect target
```

```text
https://github.com/o/r redirects to https://evil.example/ and an unconditional helper answers for evil.example
```

### Claims

#### C1

```text
C1: a stored token never serializes to Inertia props or JSON responses
```

```text
token leak to the browser or to any reader of page props/logs
```

GitSourceCredential model \(src\/models\/git\_source\_credential\.rs\)

```text
any credential row the user stored
```

\#\[serde\(skip\)\] on the token field plus props built as a host list only \(settings\:\:show\, repositories\:\:new\)

Settings\.tsx and Repositories\/New\.tsx render from props

```text
page props JSON contains no token field and no token substring (asserted in tests)
```

```text
a future serde_json::to_value(&credential) call, a DB dump, or error logging; runtime boundary tests assert absence, Rust strong types + serde attribute give construction-centralised enforcement, predicate not proved
```

#### C2

```text
C2: the token never appears in any child git process argv
```

```text
token visible via ps or /proc/<pid>/cmdline to every local user
```

support\:\:git\_source \(credential\_helper\_args \+ credential\_env\)

```text
any stored credential plus a matching https URL
```

argv carries only the \-c credential\.helper script that reads KILN\_GIT\_SOURCE\_TOKEN from the child env\; processes built via support\:\:shell\(\) with no env inheritance

repositories\.rs store\, install\_agent\_skill\.rs\, install\_agent\_plugin\.rs

```text
captured argv (process::fake invocation args or /proc cmdline) contains no token substring
```

```text
git echoing a userinfo URL in its own errors (userinfo URLs rejected at validation and output scrubbed by sanitize_error); wrapper scripts logging argv; strength: construction-centralised, runtime-tested, not proved
```

#### C3

```text
C3: the plaintext token is never at rest in the database
```

```text
DB file, WAL, or backup leak exposes the token
```

GitSourceCredential model column

```text
the token form field
```

token column typed Encrypted\<String\> encrypted with APP\_KEY before write

migration \+ model\; only credential\_env ever decrypts

```text
raw column bytes differ from the token and decrypt back to it (round-trip law L3)
```

```text
APP_KEY leak, SQL query logging, backups; outside the code boundary, named as risk Y5
```

#### C4

```text
C4: an invalid host (empty, scheme, userinfo, path, slash, control chars) cannot be stored as a credential key
```

```text
credential would be attached to the wrong origin or enable SSRF-style misuse
```

normalize\_host smart constructor

```text
the host form field on /settings/git-source-credentials
```

normalize\_host returns Err\(Refusal\) before any write\; store refuses and leaves prior state intact

settings credential routes\; credential\_env reads only normalized rows

```text
422 response and no row in git_source_credentials
```

```text
a direct DB insert bypassing the model; mitigated by unique(user_id, host) and contract test on the table shape
```

### States

Admitted

```text
host strings accepted by normalize_host (labels/digits/hyphens/dots, optional :port, normalized lowercase without trailing dot); https import/install URLs; token strings 1..255 chars
```

git\_source\_credential \/ git\_source

Excluded

```text
plaintext token in the DB, props, argv, logs or errors; userinfo URLs; credential attachment to non-https schemes or non-matching hosts; symlinked or escaping install dirs; a failed import/install leaving a row or directory
```

constructors C1\-C4 \+ validation \+ containment check

Unknown

```text
IDN/punycode host equivalence (github.com vs its punycode form) - treated as different hosts, conservatively no credential attached
```

git\_source host matching

Unknown

```text
git behavior on cross-host redirects: the helper answers per requested host from stdin, so a redirected request to a non-matching host gets no credential; whether the remote still succeeds is external; residue recorded as risk Y4
```

git child process \(external\)

### Models

None.

### Closure

```text
Safety: a stored token never leaves via argv, logs, errors, props, or plaintext DB (claims C1-C3)
```

Safety

Pass

DesignedNotBuilt

```text
constructors (serde skip, Encrypted column, env-only helper, shell no-inherit) + laws L1/L2/L3 + contract tests; bypasses named in claims and risks Y6/Y7
```

##### Evidence

None.

```text
Inhabitation: a valid credential row and a matching https URL are constructible through the public store route
```

Inhabitation

Pass

DesignedNotBuilt

```text
normalize_host admits the documented host domain; store upserts; tests/settings + tests/git_source_credentials will observe a row plus host-only listing
```

##### Evidence

None.

```text
Public reachability: a signed-in user reaches the credential routes, import and skill/plugin install through the web driving ports
```

PublicReachability

Pass

DesignedNotBuilt

```text
routes registered inside the Authenticate group (src/routes/web.rs); handlers take Authenticated<User>; guests redirected
```

##### Evidence

None.

```text
Liveness: no eventual-progress claim exists - all flows are bounded synchronous HTTP plus one-shot child processes
```

Liveness

Pass

DesignedNotBuilt

```text
liveness non-applicable by construction (decision: formal verification); no model checker required, so no INDETERMINATE model claim
```

##### Evidence

None.

### Risks

#### Y1

Stressor

```text
git stderr/stdout echoing a URL with userinfo or the token on authentication failure (refuted R1)
```

```text
inline refusal with a sanitized message naming only the host
```

```text
generic authentication-failed hint per host
```

```text
token bytes (raw or percent-encoded), userinfo, or private IPs in any error or log
```

```text
userinfo URLs are rejected at validation before any network call; sanitize_error also strips percent-encoded forms; law L2 tests the scrubber
```

support\:\:git\_source\:\:sanitize\_error

#### Y2

Stressor

```text
process killed (SIGKILL) between the temp clone and the rename into repository_dir (refuted R2)
```

```text
on handled failures the row, temp dir and final dir are all removed (K7)
```

```text
a leftover storage imports/{id}.tmp until the next import of that id or a retention sweep
```

```text
a repository row without a complete bare dir, or a partial dir at the final path
```

```text
an unhandled crash can leave the row plus a tmp dir; the import re-run removes both before cloning; recorded here as the single crash window
```

src\/http\/handlers\/repositories\.rs store

#### Y3

Stressor

```text
a cloned or copied package contains symlinks pointing outside the configured base
```

```text
containment check: canonicalize the install dir, require the configured base as prefix, reject any symlink component (law L5)
```

```text
installing the package only when the check passes
```

```text
installing such a package; any read through it afterwards
```

```text
TOCTOU between check and use is narrow (single-user storage dir); re-check after clone before rename
```

src\/actions\/install\_agent\_skill\.rs \+ install\_agent\_plugin\.rs

#### Y4

Stressor

```text
import/install URL redirects or DNS-rebinds to a private IP (SSRF)
```

```text
scheme/host validation before any network call; helper answers only for the matching host (refuted R4)
```

```text
error messages naming the URL host only
```

```text
private-IP metadata in errors or logs
```

```text
kiln must be able to fetch the URL by design, so host allowlisting is out of scope; only error leakage is prevented (K8)
```

repositories\.rs \+ sanitize\_error

#### Y5

SinglePointOfFailure

```text
APP_KEY rotation or loss makes stored tokens undecryptable
```

```text
all other account data unaffected
```

```text
the user re-enters credentials after a key change
```

```text
any plaintext fallback storage
```

```text
stored credentials become unreadable and are treated as absent; re-adding is the remedy
```

instance admin \(host\)

#### Y6

Bypass

```text
future code serializing the credential model directly (serde_json::to_value) or a new page reading the row
```

```text
#[serde(skip)] plus props built as host lists
```

```text
host lists in props
```

```text
token in any response payload
```

```text
covered by contract test asserting props and DB shape; no static proof (Rust attribute, not a type-level guarantee)
```

GitSourceCredential model

#### Y7

Bypass

```text
a foreign same-uid process reading /proc/<pid>/environ of the short-lived git child
```

```text
child processes get no inherited env (support::shell) and only the explicit KILN_GIT_SOURCE_TOKEN; short-lived
```

```text
the git child itself reading its own env
```

```text
persisting env anywhere
```

```text
OS-level visibility of a child env to the same uid remains; accepted as a host-level limit, not closable in code
```

host OS

### Architectural tests

#### T1

```text
P3: a real-git import test (real git binary cloning a local file:// fixture, no process::fake) plus failure cleanup leaving no row and no directory
```

tests\/git\_source\_credentials\.rs

```text
cargo test --test git_source_credentials
```

#### T2

```text
P1+P2: credential store encrypted at rest, never serialized, Settings lists hosts only; stored credential authenticates a private import and a private skill/plugin install
```

tests\/git\_source\_credentials\.rs \+ tests\/settings\.rs

```text
cargo test --test git_source_credentials --test settings
```

#### T3

```text
P2: the token never appears in argv, logs or errors - argv captured from the child process, sanitized error asserted token-free, helper transcript shows host-gated answers
```

tests\/git\_source\_credentials\.rs

```text
cargo test --test git_source_credentials credential_helper_and_argv
```

### Contract tests

#### T4

```text
P1+P2: credential store contract - table shape, encrypted column, serde-skip, host-only listing
```

database\/migrations\/2026\_12\_14\_000000\_create\_git\_source\_credentials\_table\.rs \+ src\/models\/git\_source\_credential\.rs

migration \+ GitSourceCredential model

src\/http\/handlers\/settings\.rs\, src\/http\/handlers\/repositories\.rs\, src\/actions\/install\_agent\_skill\.rs\, src\/actions\/install\_agent\_plugin\.rs

```text
hosts listed; raw column is ciphertext; no token in any response payload
```

tests\/git\_source\_credentials\.rs

```text
cargo test --test git_source_credentials
```

#### T5

```text
P2: credential delivery contract - per-invocation helper, env-only token, host-gated answers, never argv
```

src\/support\/git\_source\.rs credential\_helper\_args \+ credential\_env \+ shell\(\)

src\/support\/git\_source\.rs

src\/http\/handlers\/repositories\.rs store\, src\/actions\/install\_agent\_skill\.rs\, src\/actions\/install\_agent\_plugin\.rs

```text
captured argv has no token; helper transcript answers only on exact host match
```

tests\/git\_source\_credentials\.rs \(fake helper CLI records stdin\/argv\/env\)

```text
cargo test --test git_source_credentials credential
```

#### T6

```text
UI props contract: git_source_hosts on Settings and Repositories/New are host strings only
```

Inertia props git\_source\_hosts produced by settings\:\:show and repositories\:\:new

src\/http\/handlers\/settings\.rs \+ src\/http\/handlers\/repositories\.rs

resources\/js\/pages\/Settings\.tsx \+ resources\/js\/pages\/Repositories\/New\.tsx

```text
props JSON contains host strings and no token; pages type-check
```

tests\/settings\.rs \+ tests\/repositories\.rs \+ npm run types\:check

```text
cargo test --test settings --test repositories && npm run types:check
```

## Slices

### S1

#### Targets

database\/migrations\/2026\_12\_14\_000000\_create\_git\_source\_credentials\_table\.rs

Create

```text
new table: id, user_id FK cascade_on_delete, host, token text (encrypted), timestamps, unique(user_id, host)
```

src\/models\/git\_source\_credential\.rs

Create

```text
model owning normalize_host, store upsert, host-only listing; token Encrypted<String> with #[serde(skip)]
```

src\/models\/mod\.rs

Extend

```text
export GitSourceCredential
```

src\/http\/handlers\/settings\.rs

Extend

```text
show passes git_source_hosts (host strings only); new store/destroy credential actions with inline validation errors
```

src\/routes\/web\.rs

Extend

```text
three routes inside the existing Authenticate group beside the other /settings routes
```

resources\/js\/pages\/Settings\.tsx

Extend

```text
new Git source credentials section (sixth anchored section) listing hosts with add/replace/delete forms
```

tests\/git\_source\_credentials\.rs

Create

```text
oracle: encrypted-not-plaintext at rest, never serialized, hosts-only listing, host validation refusals, CRUD via HTTP
```

tests\/git\_source\_credentials\.rs

#### Verification

```text
cargo test --test git_source_credentials
cargo test --test settings
cargo clippy --all-targets && cargo fmt --check
npm run types:check && npm run check && npm run build
```

#### Supports

tests\/settings\.rs

tests\/common\/mod\.rs

None.

None.

#### Public oracle

```text
signed-in user posts host=GitHub.COM token=secret to /settings/git-source-credentials, then GET /settings
```

```text
row stored with normalized host github.com; the page props list contains github.com and no token value; the raw DB column is ciphertext, not secret
```

```text
page props contain the token, the DB column holds plaintext, or the stored host is not normalized
```

##### Promises

P1

P2

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

git\_source\_credentials

database\/migrations\/2026\_12\_14\_000000\_create\_git\_source\_credentials\_table\.rs\:1

CreateNew

```text
new forward-only create-table migration; schema-builder style reused from database/migrations/2026_12_03_120000_create_agent_tables.rs
```

GitSourceCredential

src\/models\/git\_source\_credential\.rs\:1

CreateNew

```text
new model; token Encrypted<String> with serde skip copied from the mirror token at src/models/mirror.rs line 26
```

pub use mirror

src\/models\/mod\.rs\:49

Reuse

```text
same one-line pub use registration; GitSourceCredential joins it
```

pub async fn show

src\/http\/handlers\/settings\.rs\:13

Reuse

```text
show field-by-field props pattern reused; git_source_hosts is built from host columns only so no token becomes a prop
```

settings\:\:update\_password

src\/routes\/web\.rs\:170

Reuse

```text
three credential routes appended beside the existing /settings routes inside the Authenticate group
```

account\-security

resources\/js\/pages\/Settings\.tsx\:30

Reuse

```text
anchored SECTIONS pattern reused for the new Git source credentials section
```

git\_source\_credentials

tests\/git\_source\_credentials\.rs\:1

CreateNew

```text
new oracle file in the HTTP feature-test style of tests/settings.rs
```

##### Impact

migration

database\/migrations\/2026\_12\_14\_000000\_create\_git\_source\_credentials\_table\.rs

Changed

```text
new forward-only create table; no existing table altered
```

model

src\/models\/git\_source\_credential\.rs

Changed

```text
new model file; owns host normalization, upsert, host-only listing
```

mod

src\/models\/mod\.rs

Changed

```text
one export line added; no existing model changed
```

handler

src\/http\/handlers\/settings\.rs

Changed

```text
show gains git_source_hosts prop; two new actions appended; existing actions untouched
```

route

src\/routes\/web\.rs

Changed

```text
three POST routes appended inside the Authenticate group; existing routes unchanged
```

page

resources\/js\/pages\/Settings\.tsx

Changed

```text
SECTIONS gains one entry; one new section element; existing sections untouched
```

test

tests\/git\_source\_credentials\.rs

Changed

```text
new oracle file; existing test files unchanged
```

##### Agreement

git\_source\_credentials table \+ GitSourceCredential model \(host normalized\, token encrypted\+skipped\)

database\/migrations\/2026\_12\_14\_000000\_create\_git\_source\_credentials\_table\.rs \+ src\/models\/git\_source\_credential\.rs

Producer

Migrated

```text
new contract created by this slice; all consumers (settings handler, import, install actions) read through the model, never raw SQL
```

git\_source\_credentials table \+ GitSourceCredential model

src\/models\/git\_source\_credential\.rs

Consumer

Migrated

```text
settings.rs store/destroy write only via GitSourceCredential::store/delete; repositories.rs and install actions will read via credential_env
```

Inertia prop git\_source\_hosts \(Vec\<String\> of normalized hosts\) on the Settings page

src\/http\/handlers\/settings\.rs show \+ resources\/js\/pages\/Settings\.tsx

Producer

Migrated

```text
props! adds git_source_hosts; value is built from host columns only, so the prop can never carry a token
```

Inertia prop git\_source\_hosts on the Settings page

resources\/js\/pages\/Settings\.tsx

Consumer

Migrated

```text
the new section renders the host list and posts host+token; TypeScript prop type is string[]
```

##### Not applicable

prefactoring

```text
S1 adds a new model, migration, routes and one page section and only appends to settings.rs; there is no existing behavior-preserving code move to make, so no L1-L6 prefactoring move applies; the existing settings tests are the unchanged oracle
```

##### Boundaries

```text
GET /settings plus POST /settings/git-source-credentials and POST /settings/git-source-credentials/delete inside the Authenticate group (src/routes/web.rs)
```

###### Driven ports

```text
git_source_credentials table via the GitSourceCredential model
```

```text
Inertia props to resources/js/pages/Settings.tsx
```

```text
handler -> model -> DB; page consumes props only, never the model row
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

src\/support\/git\_source\.rs

Create

```text
shared credential channel: normalize_host, credential_env, credential_helper_args, clone-with-credential (temp-then-move), sanitize_error, install containment check
```

src\/support\/mod\.rs

Extend

```text
export git_source module
```

src\/http\/handlers\/repositories\.rs

Extend

```text
store validates the URL (http/https, no userinfo), attaches credential_env on host match, clones to temp then moves, sanitizes errors, cleans up row+dirs on failure; new passes git_source_hosts
```

resources\/js\/pages\/Repositories\/New\.tsx

Extend

```text
import section hints inline when the typed URL host is in git_source_hosts
```

tests\/repositories\.rs

Extend

```text
extend import tests: real-git file:// import, failure cleanup, hint prop presence, userinfo rejection
```

tests\/git\_source\_credentials\.rs

Extend

```text
oracle for S2: real-git import with credential path, argv/token absence, sanitized errors, cleanup
```

tests\/git\_source\_credentials\.rs

#### Verification

```text
cargo test --test git_source_credentials
cargo test --test repositories
cargo clippy --all-targets && cargo fmt --check && npm run types:check
```

#### Supports

tests\/repositories\.rs

tests\/common\/mod\.rs

None.

None.

#### Public oracle

```text
signed-in user with a stored credential posts import_url pointing at a private local git remote fixture while a fake credential helper records its stdin/argv/env; a second run imports a real file:// repo with the real git binary
```

```text
the clone succeeds; the helper transcript shows an answer only for the matching host; captured argv contains no token; on a forced failure no row and no directory remain
```

```text
token in argv/logs/error, credential sent to a non-matching host, row or dir left behind after failure, or the file:// import not exercised by real git
```

##### Promises

P1

P2

P3

#### Prefactoring

```text
extract the import clone (credential helper args, env attach, temp-then-move, sanitize, cleanup) out of repositories.rs store into support::git_source::clone_bare, leaving the handler to validate input and orchestrate row/dir lifecycle
```

```text
public URLs clone exactly as before with no credential env; failure cleanup removes the same artifacts; existing import tests in tests/repositories.rs pass unchanged
```

tests\/repositories\.rs

##### Verification

```text
cargo test --test repositories
cargo test --test git_source_credentials
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

git\_source

src\/support\/git\_source\.rs\:1

CreateNew

```text
new shared credential-channel module created by S2
```

pub mod artifacts

src\/support\/mod\.rs\:2

Reuse

```text
one pub mod plus pub use line added
```

Process\:\:new

src\/http\/handlers\/repositories\.rs\:110

Extend

```text
the existing import clone call is extended with helper args, env attach, temp-then-move and sanitized errors
```

import\_url

resources\/js\/pages\/Repositories\/New\.tsx\:93

Extend

```text
the import field gains the credential-host hint in the existing hint slot
```

process\:\:fake

tests\/repositories\.rs\:223

Reuse

```text
existing fake-based import tests keep passing unchanged; a real-git file:// test is added beside them
```

git\_source\_credentials

tests\/git\_source\_credentials\.rs\:1

CreateNew

```text
S2 oracle tests live in the new test file
```

credential\.helper

src\/workflows\/sync\_mirror\.rs\:53

Reuse

```text
per-invocation credential-helper env pattern reused; S2 adds the stdin host gate so redirects receive nothing
```

##### Impact

support

src\/support\/git\_source\.rs

Changed

```text
new shared module created; owns the whole credential channel
```

mod

src\/support\/mod\.rs

Changed

```text
one pub use line
```

handler

src\/http\/handlers\/repositories\.rs

Changed

```text
store import branch reworked to validate+credential+temp-then-move+sanitize+cleanup; new gains one prop; create branch untouched
```

page

resources\/js\/pages\/Repositories\/New\.tsx

Changed

```text
import field hint extended; no other section touched
```

test

tests\/repositories\.rs

Changed

```text
existing import tests keep passing (public URL unchanged, K11); new tests appended
```

test

tests\/git\_source\_credentials\.rs

Changed

```text
S2 oracle tests live here alongside S1
```

##### Agreement

credential delivery\: credential\_env \+ credential\_helper\_args \+ shell\(\) env\-only token

src\/support\/git\_source\.rs

Producer

Migrated

```text
git_source produces the helper args and env; repositories.rs store consumes them for the import clone
```

credential delivery to the git child

src\/http\/handlers\/repositories\.rs\:110\-135

Consumer

Migrated

```text
store builds the clone through git_source with the env pair attached only on host match; argv carries helper script only
```

import URL validation \(http\/https only\, no userinfo\, reachable\-shape regex\)

src\/http\/handlers\/repositories\.rs\:33 \+ src\/support\/git\_source\.rs

Producer

Migrated

```text
NewRepository regex remains the input gate; git_source parse adds scheme and userinfo rules before any network call
```

Inertia prop git\_source\_hosts on Repositories\/New

src\/http\/handlers\/repositories\.rs new \+ resources\/js\/pages\/Repositories\/New\.tsx

Producer

Migrated

```text
new() passes the user host list; New.tsx consumes it for the inline hint
```

Inertia prop git\_source\_hosts on Repositories\/New

resources\/js\/pages\/Repositories\/New\.tsx

Consumer

Migrated

```text
page derives the hint from the prop by parsing the typed URL host; no token ever crosses this prop
```

##### Not applicable

None.

##### Boundaries

```text
POST /repositories with import_url (src/http/handlers/repositories.rs store) plus GET /repositories/new for the host hint
```

###### Driven ports

```text
git child process (clone --bare with per-invocation credential helper and env-only token)
```

```text
filesystem: storage imports/{id}.tmp then rename to repos/{id}.git
```

```text
repositories table row + journey_events record
```

```text
handler -> support::git_source (validation, credential_env, sanitize) -> Process/FS/DB; page consumes git_source_hosts prop only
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

src\/actions\/install\_agent\_skill\.rs

Extend

```text
git URL branch attaches credential env on host match; clone into temp then containment check then move; sanitize error; cleanup on failure
```

src\/actions\/install\_agent\_plugin\.rs

Extend

```text
same credential + containment treatment for plugin clones; manifest rename keeps containment check on the final dir
```

src\/support\/git\_source\.rs

Extend

```text
S3 consumes credential_env/clone helpers and adds the install-dir containment check (canonicalize + base prefix + no symlink component)
```

tests\/settings\.rs

Extend

```text
skill/plugin install tests extended with a local git remote (file://) auth path and cleanup assertions
```

tests\/git\_source\_credentials\.rs

Extend

```text
S3 oracle: private skill/plugin install via local git remote, no token in errors, containment/symlink rejection
```

tests\/git\_source\_credentials\.rs

#### Verification

```text
cargo test --test git_source_credentials
cargo test --test settings --test agents
cargo clippy --all-targets && cargo fmt --check
```

#### Supports

tests\/settings\.rs

tests\/agents\.rs

None.

None.

#### Public oracle

```text
signed-in user with a stored host credential installs a skill and a plugin from a private local git remote (file:// fixture clone or a fake remote using a CLI helper), plus one source dir containing a symlink escape
```

```text
both installs succeed into dirs under the configured base; the helper transcript shows a host-matched answer; the error paths name the source without credentials; the symlink source is refused with 422 and leaves no directory; agent_config updated only on success
```

```text
token in any error/log/argv, install outside the base, symlink accepted, or config updated after a failed install
```

##### Promises

P1

P2

P3

#### Prefactoring

```text
extract the shared credentialed clone + containment check (clone to temp, helper args, env attach, canonicalize/prefix/symlink check, move) into support::git_source so both install actions call one function instead of duplicating the clone call
```

```text
local-path installs, SKILL.md/manifest checks, config update and uninstall flows behave exactly as today; existing tests/settings.rs skill/plugin tests pass unchanged
```

tests\/settings\.rs

##### Verification

```text
cargo test --test settings --test agents
cargo test --test git_source_credentials
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

Process\:\:new

src\/actions\/install\_agent\_skill\.rs\:31

Extend

```text
the skill clone call is extended with credential helper args and env on host match
```

Process\:\:new

src\/actions\/install\_agent\_plugin\.rs\:41

Extend

```text
the plugin clone call gets the same credential treatment
```

git\_source

src\/support\/git\_source\.rs\:1

CreateNew

```text
S3 consumes the shared module and adds the install-dir containment check
```

agent\_skills\_are\_installed\_from\_a\_local\_directory

tests\/settings\.rs\:238

Reuse

```text
existing local-dir install tests run unchanged; git-remote auth tests are added
```

git\_source\_credentials

tests\/git\_source\_credentials\.rs\:1

CreateNew

```text
S3 oracle tests live in the new test file
```

##### Impact

action

src\/actions\/install\_agent\_skill\.rs

Changed

```text
git branch credentialed + temp/containment move + sanitized errors; local branch and uninstall untouched
```

action

src\/actions\/install\_agent\_plugin\.rs

Changed

```text
same treatment; manifest-name rename re-checked for containment on the final dir
```

support

src\/support\/git\_source\.rs

Changed

```text
gains install containment check used by both actions
```

test

tests\/settings\.rs

Changed

```text
existing local-dir skill/plugin tests keep passing; new git-remote auth tests appended
```

test

tests\/git\_source\_credentials\.rs

Changed

```text
S3 oracle tests appended
```

##### Agreement

credential env for git clones of skills\/plugins

src\/support\/git\_source\.rs credential\_env

Producer

Migrated

```text
same contract as S2 import; actions attach the env pair only on https + exact host match
```

install\-dir containment\: canonical path under the configured base\, no symlink component

src\/support\/git\_source\.rs \+ src\/support\/agent\_config\.rs\:236\,284

Consumer

Migrated

```text
both install actions run the check on the temp clone before the move and on the final dir after a manifest rename
```

users\.agent\_config JSON shape \(skills\/plugins entries with name\+source\)

src\/support\/agent\_config\.rs \+ src\/actions\/install\_agent\_skill\.rs\:66\-77

Producer

UnchangedCompatible

```text
the config shape is unchanged; source keeps the credential-free URL and no token is stored there
```

##### Not applicable

None.

##### Boundaries

```text
POST /settings/agent-skills and POST /settings/agent-plugins (src/http/handlers/agent_skills.rs:18, src/http/handlers/agent_plugins.rs:17)
```

###### Driven ports

```text
git child process (clone --depth 1 with credential env on host match)
```

```text
storage app agent-skills/{user}/{name} and agent-plugins/{user}/{name} dirs with containment + symlink rejection
```

```text
users.agent_config JSON (skills/plugins lists)
```

```text
handler -> action -> support::git_source (credential_env, containment) -> Process/FS/DB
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

src\/support\/git\_source\.rs

Extend

```text
S4 hardening lives here: scheme allowlist, userinfo rejection, credential only on https, sanitize_error scrubbing tokens/percent-encoded forms/private IPs
```

src\/http\/handlers\/repositories\.rs

Extend

```text
import_url input validation extended (no user:pass@, http/https only) before the clone
```

src\/actions\/install\_agent\_skill\.rs

Extend

```text
source URL validation: reject embedded credentials and non-http(s) git sources before cloning
```

src\/actions\/install\_agent\_plugin\.rs

Extend

```text
same source validation as skills
```

tests\/git\_source\_credentials\.rs

Extend

```text
S4 oracle: scheme/userinfo refusals, no-credential-on-http, sanitizer law tests, no token/private IP in errors
```

tests\/git\_source\_credentials\.rs

#### Verification

```text
cargo test --test git_source_credentials
cargo test
cargo clippy --all-targets && cargo fmt --check
npm run types:check && npm run check && npm run build
```

#### Supports

tests\/repositories\.rs

tests\/settings\.rs

None.

None.

#### Public oracle

```text
signed-in user submits import_url values https://user:pw@github.com/o/r, http://github.com/o/r, ftp://x/y and a skill source git@github.com:o/r.git while a credential for github.com exists; a forced clone failure is also triggered
```

```text
userinfo and non-http(s) URLs are refused 422 before any network call; the http URL clone runs with no credential env; the failed clone error names the host only and contains no token and no private IP
```

```text
any request proceeds past validation, any credential env attached to a non-https or non-matching host, or token/IP bytes in the error
```

##### Promises

P2

P3

P4

#### Prefactoring

None.

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

git\_source

src\/support\/git\_source\.rs\:1

CreateNew

```text
S4 hardening (validators + sanitizer) lives in the shared module
```

import\_url

src\/http\/handlers\/repositories\.rs\:29

Extend

```text
the import_url regex gate is extended with userinfo rejection
```

is\_git\_url

src\/actions\/install\_agent\_skill\.rs\:25

Extend

```text
git-URL detection stays; S4 rejects userinfo sources and non-https schemes before cloning
```

is\_git\_url

src\/actions\/install\_agent\_plugin\.rs\:35

Extend

```text
same source validation for plugins
```

git\_source\_credentials

tests\/git\_source\_credentials\.rs\:1

CreateNew

```text
S4 oracle tests live in the new test file
```

##### Impact

support

src\/support\/git\_source\.rs

Changed

```text
validators + sanitizer added; laws L1/L2/L4 test them
```

handler

src\/http\/handlers\/repositories\.rs

Changed

```text
import_url validation extended; clone call unchanged (already goes through git_source)
```

test

tests\/git\_source\_credentials\.rs

Changed

```text
S4 oracle appended; existing tests untouched
```

action

src\/actions\/install\_agent\_plugin\.rs

Changed

```text
plugin source validation added before the clone branch; rest unchanged
```

action

src\/actions\/install\_agent\_skill\.rs

Changed

```text
skill source validation added before the clone branch; rest unchanged
```

##### Agreement

source URL validation contract \(scheme allowlist\, no userinfo\, credential only on https exact host\)

src\/support\/git\_source\.rs parse\/validate \+ src\/http\/handlers\/repositories\.rs \+ src\/actions\/install\_agent\_\*\.rs

Producer

Migrated

```text
git_source validates once; all three call sites consume the decision and never re-implement it
```

sanitized error surface \(refusal message \+ last\_error\-style strings\)

src\/support\/git\_source\.rs sanitize\_error \+ src\/support\/refusal\.rs

Consumer

Migrated

```text
every user-facing error from clone/install passes sanitize_error; tests assert no token/private IP
```

##### Not applicable

prefactoring

```text
S4 only adds validators and the sanitizer next to the existing ones (same shape as validate_branch_name); no existing code is moved, so no L1-L6 prefactoring move applies
```

##### Boundaries

```text
the same web inputs: import_url on POST /repositories, source on /settings/agent-skills and /settings/agent-plugins, host on /settings/git-source-credentials
```

###### Driven ports

```text
URL/host validators and sanitize_error in src/support/git_source.rs
```

```text
captured process argv and error strings in tests
```

```text
handlers/actions -> git_source validators/sanitizer; nothing reaches git or a refusal message without passing them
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

None.
