# Architecture brief: secrets\-redaction

## Paradigm

object_oriented

## Shared records

### Decisions

#### D1

```text
Authorization: environments::store, environments::destroy and the new per-key endpoints all authorize RepositoryPolicy::admin (src/models/repository.rs:76) server-side; the deploy-target UI section in Repositories/Show.tsx and the environment (deploy gate) field in Workflows/New.tsx gate on the existing can_admin prop (repositories.rs:213) instead of can_write; workflow_builder passes can_admin the same way repositories::show already does.
```
Governed slices: S1, S3

#### D2

```text
Redaction owner: move mask_secrets out of src/workflows/build_pipeline.rs:1028 into a new shared owner src/support/redaction.rs as Redactor (built from a repository's secret-value list) with mask(text) -> String; every surface that persists or returns command/tool/log text applies it before storing and before broadcasting/returning: build step stream + stored output (build_pipeline.rs:831 already), console run stream + row + error string (jobs/console_run.rs), agent session lines record + broadcast (workflows/agent_session.rs:499) and agent_run result/error (agent_session.rs:45), search excerpts (handlers/search.rs, defense in depth on top of redact-before-persist), and journey/notification summaries centrally in actions/record_journey.rs record_event.
```
Governed slices: S4, S5

#### D3

```text
Per-key merge: new sub-resource endpoints under /repositories/{id}/environments (add, set/rotate one key, delete one key, optional plain edit) decrypt the one encrypted JSON blob, validate the name with a VariableName smart constructor (env-var format ^[A-Za-z_][A-Za-z0-9_]*$, max 64 chars, duplicate refused on add), treat an empty submitted value as a no-op, merge only that key, and re-encrypt as the same single JSON object; the whole-blob replace on update is removed so saving can never wipe other keys.
```
Governed slices: S2, S3

#### D4

```text
Write-only values: the Inertia props for environments become a summary projection (id, name, per-key {name, secret flag, last-updated}, timestamps) built by a new Environment::summary(); Environment.variables keeps #[serde(skip)] so no serialization path sends values to the browser.
```
Governed slices: S2, S3

#### D5

```text
Audit: reuse actions::record_journey (kinds render under the admin history group via the environment. prefix in JourneyEvent::KIND_GROUPS) with key-level kinds environment.key.added / environment.key.rotated / environment.key.deleted plus environment.added / environment.retired; summaries carry names/counts only, actor and time; no new audit table.
```
Governed slices: S5

#### D6

```text
Concurrency: the per-key merge runs as one database transaction holding a row lock on the environment row, so concurrent key edits serialize and no update is lost; a crash mid-write rolls back atomically via the transaction. Claim-to-checker: no Quint/TLA model is added — quint and TLA+ are not installed on this platform (java only), the only shared-state claim is closed by the lock+transaction by construction plus an integration test with two concurrent posts, and the pure laws (merge, mask, round-trip) are checked as Broad property tests with declared generators; nothing is recorded as model-PASS.
```
Governed slices: S2, S4

#### D7

```text
Secret-value list per execution context: Redactor::for_repository collects every environment's secret-flagged values (Environment::secrets plus looks_secret-named needs outputs), the decrypted mirror token, and configured provider keys (config/llm.rs); git access tokens are stored only as SHA-256 (support/git_token.rs) so they are never raw-persistable — paths that hold them keep the existing never-log rule (sync_mirror.rs:66 already masks the URL).
```
Governed slices: S4

#### D8

```text
Masking safety: needles shorter than 4 bytes or empty are never used for replacement, so short/empty secret values cannot mask all text; longer needles are replaced first (the existing sort_by_key(Reverse(len)) at build_pipeline.rs:488); the replacement token stays [redacted].
```
Governed slices: S4

#### D9

```text
UI shape: the deploy-target section of Repositories/Show.tsx moves into one dedicated component (per-environment key list with secret/plain badge and last-updated, add-key / set-rotate write-only input / delete-key confirm / edit-plain, inline errors via shared FormField/ConfirmForm), gated by can_admin; the blank-textarea whole-blob editor is deleted.
```
Governed slices: S1, S3

### Constraints

#### K1

```text
No secret value is ever sent to the browser: Environment.variables stays #[serde(skip)] and every page prop uses the summary projection (names, secret flag, last-updated) only.
```
Governed slices: S2, S3

#### K2

```text
The stored blob stays one encrypted JSON object per environment; rows written the older plain-string form stay readable (Environment::entries already accepts both) and every write produces the object form.
```
Governed slices: S2

#### K3

```text
Variable names must match ^[A-Za-z_][A-Za-z0-9_]*$ and max 64 chars and be unique per environment; the secret: prefix and the looks_secret name heuristics keep marking secrets.
```
Governed slices: S2, S3

#### K4

```text
Masking uses only needles of at least 4 bytes, longest first, replacing with [redacted]; empty or shorter values are never needles.
```
Governed slices: S4

#### K5

```text
Journey/audit summaries contain environment and key names and counts only — never values — plus actor and time; record_event applies the Redactor centrally as defense in depth.
```
Governed slices: S4, S5

#### K6

```text
Every environment mutation (create, key add/rotate/delete, retire) authorizes RepositoryPolicy::admin server-side; a write member receives 403.
```
Governed slices: S1, S2

#### K7

```text
Job/env delivery semantics are unchanged: any job may use environment_vars, a deploy job with environment keeps its person-approval gate (definition.rs deploy rules, build_deploy_approvals.rs), and values pass only to child jobs as before.
```
Governed slices: S6

#### K8

```text
Out of scope: external secret managers (Vault/1Password/SOPS), per-workflow/per-job secret namespaces beyond environments and environment_vars, and MCP/provider credential storage (#17); binary artifacts are documented as not practically redactable.
```
Governed slices: S4

### Reuse

None.

### Impact

None.

### Agreement

None.

### Not applicable

None.

### Boundaries

```text
HTTP routes: POST/DELETE /repositories/{id}/environments and the new per-key sub-routes (environments.rs via routes/web.rs:92-93), GET repository page (repositories.rs:show), GET search, GET history; queue jobs ConsoleRunJob; workflows build_pipeline and agent_session
```

#### Driven ports

```text
Postgres tables (environments, build_steps, console_runs, agent_session_lines, agent_runs, journey_events, notifications)
```

```text
Reverb private broadcast channels (console.{id}, agent-runs.{id}, builds.{id})
```

```text
Mailer (NotificationMail)
```

```text
handlers/jobs/workflows depend inward on actions (record_journey) and the support::redaction Redactor plus models; models never depend on handlers; adapters (db, broadcast, mail) are only reached from handlers/actions/jobs
```

#### Failures

##### B1

```text
A non-admin (write-role) member posts to any /repositories/{id}/environments mutation
```

Refusal

```text
403 response, no row created or changed, no journey event written
```

##### B2

```text
A key submit carries an invalid name (outside the env-var grammar, over 64 chars) or a duplicate name on add
```

Refusal

```text
refusal with the reason in the response; entries() of the blob byte-identical afterwards
```

##### B3

```text
A key submit carries an empty value
```

Refusal

```text
no-op: response succeeds, the stored blob and all other keys are unchanged, no wipe
```

### Observations

```text
Scan of HTTP response bodies and DB rows (environments.variables aside, build_steps.output, console_runs.output, agent_session_lines.content, agent_runs.result, journey_events.summary, notifications) for the raw known secret value
```

boolean\: raw value absent\/present

```text
a present value that was masked vs never present; also cannot see values that were never stored
```

```text
Environment summary prop: per-key name, secret/plain flag, last-updated metadata as rendered/serialized
```

list of \{name\, secret\, updated\_at\}

```text
the value behind any key (by design); cannot detect a leak through a non-summary prop
```

```text
History page rows for environment.* kinds: kind, summary text, actor, created_at
```

rendered journey events

```text
events recorded under a different kind prefix
```

```text
Redactor::mask output for a given input text and secret list
```

string

```text
whether an unlisted secret appears in the text (only listed needles are masked)
```

### Equality

decrypted entries\(\) observation \(name\, value\, secret\-flag set\)

```text
Two environment blobs are equal iff their entries() maps agree on every (name, value, secret) triple; the encrypted bytes and the storage form (legacy string vs object) may differ
```

### Constructors

VariableName\:\:parse

fn parse\(\&str\) \-\> Result\<VariableName\, Refusal\> — refuses anything outside \^\[A\-Za\-z\_\]\[A\-Za\-z0\-9\_\]\*\$ or longer than 64 chars with the reason in the Refusal

Redactor\:\:new

fn new\(values\: Vec\<String\>\) \-\> Redactor — keeps only needles of \>\= 4 bytes\, sorted longest\-first\; mask\(\&self\, text\: \&str\) \-\> String replaces each needle with \[redacted\]

Environment\:\:merge\_key

fn merge\_key\(\&mut self\, name\: VariableName\, value\: \&str\, secret\: bool\) \-\> Result\<MergeOutcome\, Refusal\> — empty value is a no\-op\, duplicate name on add is refused\, otherwise sets\/replaces that one key and re\-encrypts the single JSON blob\; runs inside the caller\'s locked transaction

### Laws

#### L1

```text
Merging one key into an environment blob preserves every other key's (name, value, secret) entry exactly; an empty value changes nothing; a duplicate name on add is refused
```

Invariant

Domain

src\/models\/environment\.rs

##### Treatment

Broad

###### Generator

```text
valid entries map (1..=32 keys, env-var names, values 0..=64 bytes incl. empty), one operation tag (add/set/delete/no-op), one target key
```

map size \<\= 32\, value length \<\= 64

seeded RNG \(proptest\-style\)\, seed printed on failure for replay\; must include the old counterexample\: whole\-blob replace wiping sibling keys

###### Must include

```text
empty value submit
```

```text
add of an existing name
```

```text
legacy plain-string row
```

1 merge applied to 1 blob

```text
shrink toward smallest map and shortest values
```

```text
entries() of the resulting blob compared against the model map (not the production merge)
```

```text
any pre-existing (name,value,secret) triple missing or changed after the merge
```

##### Evidence

None.

#### L2

```text
mask(text, needles) contains no needle of at least 4 bytes, keeps all non-needle text, and never masks when the needle list holds only empty or short values; masking is idempotent (mask of mask equals mask)
```

Invariant

Domain

src\/support\/redaction\.rs

##### Treatment

Broad

###### Generator

```text
text 0..=512 bytes built from an alphabet plus embedded needles; needle list 0..=16 values of length 0..=32 incl. empty, 1-3 bytes, and overlapping needles
```

text \<\= 512 bytes\, \<\= 16 needles

seeded RNG\, replayable seed on failure\; must include the old counterexample\: a short secret masking all text

###### Must include

```text
empty needle list
```

```text
needle shorter than 4 bytes
```

```text
two overlapping needles sharing a prefix
```

single mask call\; idempotence applies mask twice

```text
shrink text and needle lengths toward the threshold boundary 3 vs 4 bytes
```

```text
direct contains() scan for each kept needle plus equality against a reference masker built needle-by-needle from the sorted list
```

```text
output contains a kept needle, or differs from mask applied twice
```

##### Evidence

None.

#### L3

```text
encrypt-then-decrypt of a merged blob round-trips to the same entries() map, and a legacy plain-string row decodes to the same entries as before the change (representation change owes both round trips)
```

RoundTrip

Domain

src\/models\/environment\.rs

##### Treatment

Broad

###### Generator

```text
same entries-map domain as the merge law, serialized both as object form and legacy string form
```

map size \<\= 32 keys

seeded\, replayable\; must include the pre\-change blob shape of an existing row

###### Must include

```text
legacy string value
```

```text
object with explicit secret flag
```

```text
object without flag, falling back to looks_secret
```

1 encode plus 1 decode

```text
shrink toward empty map and single-key maps
```

```text
serde_json reference parse of the decrypted plaintext compared to entries()
```

```text
entries() after round trip differs from the reference parse, or a legacy row stops parsing
```

##### Evidence

None.

#### L4

```text
VariableName::parse accepts exactly the env-var grammar (letter or underscore first, then letters/digits/underscores) up to 64 chars and refuses everything else with a reason
```

Invariant

Domain

src\/models\/environment\.rs

##### Treatment

Finite

###### Cases

```text
FOO
```

```text
_X1
```

```text
A-B
```

```text
1A
```

```text
empty-string
```

```text
64-char name
```

```text
65-char name
```

```text
name with space
```

```text
closed finite domain of the name grammar; the cases cover both the accept and the refuse sides
```

##### Evidence

None.

### Refuted

```text
Redacting only at search/return time is enough to keep secrets out of stored data
```

```text
stored rows stay raw, so every new reader, export or direct query leaks them (review S-2: build step output, console_runs.output and agent_session_lines are stored and searchable raw today)
```

```text
console_runs.output holds the raw secret after a console command echoes it, and the search ILIKE excerpt then matches it
```

### Claims

#### C1

```text
No HTTP response or serialized prop contains an environment secret value
```

```text
secret disclosure to any repository viewer
```

src\/models\/environment\.rs serialization plus repositories\.rs show summary projection

```text
any environment row, legacy or object form, any key set
```

serde skip on variables plus the Environment\:\:summary projection

Inertia props for Repositories\/Show

```text
O1 scan of the response body
```

```text
a non-serde debug dump or a future prop serializing the model directly; closed by the props architectural test and the O1 scan
```

#### C2

```text
A refused key operation (invalid or duplicate name) leaves the stored blob byte-identical
```

```text
silent data loss or corruption of other keys
```

src\/models\/environment\.rs

```text
any submitted name and value pair
```

VariableName\:\:parse and the merge\_key refusal path run before any write

environments handler per\-key endpoints

```text
entries() unchanged plus the refusal reason in the response
```

```text
direct DB writers outside the model and deserialization of a hand-crafted blob; the blob is written only through merge_key inside the locked transaction
```

#### C3

```text
Masked surfaces never contain a listed secret of at least 4 bytes, while short or empty values never cause blanket masking
```

```text
secret leak, or conversely every log line becoming redacted
```

src\/support\/redaction\.rs

```text
any text plus any repository secret list
```

Redactor\:\:new needle filter plus longest\-first replace

build\_pipeline\, console\_run\, agent\_session\, search\, record\_journey

```text
O1 and O4 scans
```

```text
a surface persisting raw before the redactor runs; closed by applying the redactor at each persist/return site named in the redaction-owner decision plus the search-excerpt defense in depth
```

### States

Admitted

```text
Legacy environment rows whose variables blob is a plain JSON string map without per-key objects, read via the string branch of Environment::entries
```

src\/models\/environment\.rs

Admitted

```text
Empty variables blob, environments with zero keys, and secret values shorter than 4 bytes (stored, but never used as mask needles)
```

src\/models\/environment\.rs

Excluded

```text
Secret values present in HTTP responses, Inertia props, broadcast payloads, journey or notification summaries, or stored log, transcript or search rows
```

all writers named in the redaction\-owner decision

Excluded

```text
Environment mutations by non-admin members (403 before any write) and invalid or duplicate key names (refusal before any write)
```

src\/http\/handlers\/environments\.rs

Unknown

```text
Binary build artifacts are not practically redactable and are documented as such; only their text logs are masked
```

src\/support\/artifacts\.rs

### Models

None.

### Closure

```text
environment management and redaction design (S1-S6)
```

Safety

Pass

DesignedNotBuilt

```text
excluded states are enforced at the owning boundary: RepositoryPolicy::admin checked server-side before any write (claim 3), VariableName::parse and merge_key refuse before any write, serde skip plus summary projection keeps values out of responses, Redactor applied before persist/return at every named surface; bypasses named in the risk records
```

##### Evidence

None.

```text
environment management and redaction design (S1-S6)
```

Inhabitation

Pass

DesignedNotBuilt

```text
valid states exist and are constructible: an admin can create an environment, add valid keys, rotate and delete them; legacy rows parse through the admitted string branch; empty and short values are admitted states with defined behavior
```

##### Evidence

None.

```text
environment management and redaction design (S1-S6)
```

PublicReachability

Pass

DesignedNotBuilt

```text
every slice's behavior is reachable from its driving port: POST/DELETE environment routes (web.rs:92-93 plus new per-key routes), the repository page, search, history, console and agent runs; slice public-oracles name the stimulus
```

##### Evidence

None.

```text
deploy approval gate and job env delivery (S6)
```

Liveness

Pass

DesignedNotBuilt

```text
no new liveness claim: the feature adds no eventual-progress property; the preserved deploy gate already waits for a person decision (build_deploy_approvals.rs) and is covered by existing approval tests — non-applicability of a new model is because no new state machine, protocol step or fairness assumption is introduced
```

##### Evidence

None.

### Risks

#### Y1

Stressor

```text
Two admins concurrently add/rotate different keys of the same environment (read-decrypt-merge-encrypt race)
```

```text
no lost update: every committed key operation survives
```

```text
serialized merges, one at a time
```

```text
one key's write erasing another's
```

```text
correctness rests on the row lock plus single transaction, verified by a two-concurrent-posts integration test; if the lock is dropped the race returns
```

src\/http\/handlers\/environments\.rs

#### Y2

SinglePointOfFailure

```text
A writer persists raw output before the Redactor runs (new log surface added later without masking)
```

```text
all current surfaces listed in the redaction-owner decision are masked before persist
```

```text
text logs, transcripts, search excerpts, summaries masked
```

```text
raw secret in any stored row or broadcast
```

```text
search handler re-masks excerpts as defense in depth, but the DB row would still hold the raw value until re-persisted; the architectural test enumerates persist sites of command/tool output
```

src\/support\/redaction\.rs

#### Y3

Bypass

```text
Deserialization or a non-serde dump path that materializes Environment.variables outside the summary projection
```

```text
serde skip on variables plus summary-only props
```

```text
server-side decrypt inside merge_key and job_envs only
```

```text
values in any response, broadcast or mail
```

```text
a future prop serializing the model directly or a tracing dump of the struct would leak; closed by the props architectural test and O1 response scans
```

src\/models\/environment\.rs

#### Y4

Bypass

```text
Provider keys, git tokens and mirror tokens appearing in error strings: provider error text can echo the request, and the git token exists raw only in the single creation response
```

```text
git tokens stored as SHA-256 only (support/git_token.rs), mirror URL masked (sync_mirror.rs:66), provider keys never logged
```

```text
masking of provider keys and the decrypted mirror token in every error/summary path via Redactor::for_repository
```

```text
any of the three in logs, stored errors, or responses other than the one-time token display
```

```text
a git token a user pastes into a console command is masked only if the token is in the redactor list, which it is not after creation — documented limit, owner accepts
```

src\/services\/llm\.rs and src\/support\/git\_token\.rs

### Architectural tests

None.

### Contract tests

None.

## Slices

### S1

#### Targets

src\/http\/handlers\/environments\.rs

Extend

```text
store/destroy switch to RepositoryPolicy::admin
```

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

```text
deploy-target section gates on can_admin
```

resources\/js\/pages\/Workflows\/New\.tsx

Extend

```text
environment (deploy gate) field hidden for non-admins
```

src\/http\/handlers\/workflow\_builder\.rs

Extend

```text
pass can_admin prop like repositories::show
```

tests\/secrets\.rs

Extend

```text
403 and UI-gate feature tests live beside the existing secrets tests
```

tests\/secrets\.rs

#### Verification

```text
cargo test --test secrets
```

#### Supports

None.

None.

None.

#### Public oracle

```text
A write-role (non-admin) member posts to /repositories/{id}/environments and opens the repository page and workflow builder
```

```text
403 on the post with no row or journey event created; deploy-target controls and the deploy-gate field absent from the rendered pages
```

```text
Any 2xx or redirect, any created/changed row, or the controls rendered for the non-admin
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

admin

src\/models\/repository\.rs\:76

Reuse

```text
existing admin policy predicate is the server-side gate; only the authorize argument changes from write to admin
```

can\_admin

src\/http\/handlers\/repositories\.rs\:213

Reuse

```text
existing prop and page gating pattern (Show.tsx:735,758) is reused for the deploy-target and workflow-builder controls
```

store

src\/http\/handlers\/environments\.rs\:54

Reuse

```text
the store/destroy handlers are reused; only their authorize argument changes
```

can\_admin

resources\/js\/pages\/Repositories\/Show\.tsx\:735

Reuse

```text
the settings-tab can_admin gating is reused for the deploy-target section
```

environment

resources\/js\/pages\/Workflows\/New\.tsx\:309

Reuse

```text
the existing deploy-gate field is reused, only hidden for non-admins
```

new

src\/http\/handlers\/workflow\_builder\.rs\:12

Extend

```text
the builder handler gains the can_admin prop the same way repositories::show computes it
```

common

tests\/secrets\.rs\:5

Extend

```text
the new 403 tests reuse the existing secrets test harness and seeded repository fixtures
```

##### Impact

authorization

src\/http\/handlers\/environments\.rs\:63

Changed

```text
store authorizes admin instead of write; destroy likewise at line 110
```

ui\-gate

resources\/js\/pages\/Repositories\/Show\.tsx\:619

Changed

```text
deploy-target section renders under can_admin instead of can_write
```

prop

src\/http\/handlers\/workflow\_builder\.rs

Changed

```text
handler adds can_admin to its props so Workflows/New.tsx can hide the deploy-gate field
```

ui

resources\/js\/pages\/Workflows\/New\.tsx\:309

Changed

```text
the deploy-gate environment field is hidden when can_admin is false
```

test

tests\/secrets\.rs\:5

Changed

```text
new tests assert the write member gets 403 and the controls are hidden
```

##### Agreement

authorization contract of POST\/DELETE \/repositories\/\{id\}\/environments

src\/routes\/web\.rs\:92

Producer

Migrated

```text
the server now refuses non-admin members with 403; the 403 is the enforcement, the hidden controls are the UX
```

authorization contract of POST\/DELETE \/repositories\/\{id\}\/environments

src\/routes\/web\.rs\:92

Consumer

Migrated

```text
Show.tsx and Workflows/New.tsx forms are hidden for non-admins, matching the server refusal
```

##### Not applicable

contract_tests

```text
The HTTP authorization contract lives in one deployable changed in the same commit; it is covered by the S1 feature tests and the architectural test, and no persisted or wire data outlives the producer
```

prefactoring

```text
The change is a policy-argument swap plus a gate condition; no structural move is needed and the existing repository/member tests are the oracle
```

##### Boundaries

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

###### T6

```text
No route under /repositories/{id}/environments authorizes below RepositoryPolicy::admin; the deploy-target and deploy-gate controls render only when can_admin
```

tests\/secrets\.rs

```text
cargo test --test secrets
```

##### Contract tests

None.

### S2

#### Targets

src\/http\/handlers\/environments\.rs

Extend

```text
per-key sub-resource endpoints; whole-blob replace on update removed
```

src\/models\/environment\.rs

Extend

```text
VariableName, merge_key, summary projection
```

src\/routes\/web\.rs

Extend

```text
new per-key routes beside web.rs:92-93
```

tests\/secrets\.rs

Extend

```text
merge/rotate/delete/no-op/validation/concurrency feature tests
```

tests\/secrets\.rs

#### Verification

```text
cargo test --test secrets merge
```

#### Supports

None.

None.

None.

#### Public oracle

```text
An admin posts one key to an existing environment holding two other keys, then an empty value, an invalid name and a duplicate name
```

```text
Only the posted key is added or rotated; the other keys' entries are identical; the empty submit is a no-op; invalid and duplicate names are refused with a reason; the blob stays one encrypted JSON object readable by older readers
```

```text
Any sibling key missing or changed, a wipe on empty submit, or an accepted invalid/duplicate name
```

##### Promises

P2

#### Prefactoring

```text
Move per-key parsing, name validation and the merge from the handler into Environment model methods (VariableName::parse, merge_key, summary)
```

```text
Whole-blob create path, the single encrypted blob, the secret: prefix and looks_secret marking, and all existing environment tests
```

tests\/workflows\.rs

##### Verification

```text
cargo test --test workflows
cargo test --test secrets
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

entries

src\/models\/environment\.rs\:25

Reuse

```text
the decrypted view and the secret-name heuristic stay the single readers of the blob; merge writes the same shapes
```

parse\_variables

src\/http\/handlers\/environments\.rs\:22

Extend

```text
the secret: prefix and KEY=value parsing move beside the merge as the per-key input parser, keeping the same marking rules
```

Refusal

src\/support\/refusal\.rs\:8

Reuse

```text
invalid/duplicate names and parse errors reuse the existing refusal channel with a reason, leaving state intact
```

environments

src\/routes\/web\.rs\:92

Extend

```text
the new per-key sub-routes sit beside the existing environment routes
```

common

tests\/secrets\.rs\:5

Extend

```text
merge/no-op/refusal/concurrency tests reuse the existing secrets test harness
```

##### Impact

handler

src\/http\/handlers\/environments\.rs\:63

Changed

```text
update path no longer replaces the whole blob; new key endpoints merge per key inside a locked transaction
```

model

src\/models\/environment\.rs

Changed

```text
gains VariableName, merge_key and summary; entries/secrets/looks_secret semantics unchanged
```

routes

src\/routes\/web\.rs\:92

Changed

```text
adds the per-key sub-routes
```

test

tests\/secrets\.rs\:5

Changed

```text
new tests cover per-key merge, empty no-op, invalid/duplicate refusal, blob compat and the concurrent-posts race
```

##### Agreement

environments\.variables encrypted single\-JSON\-blob format \(object form plus legacy string form\)

src\/models\/environment\.rs

Producer

UnchangedCompatible

```text
writes keep the object form inside one encrypted blob; legacy string rows remain readable
```

environments\.variables encrypted single\-JSON\-blob format \(object form plus legacy string form\)

src\/models\/environment\.rs

Consumer

UnchangedCompatible

```text
build_pipeline job_envs and any older reader consume entries() exactly as before
```

##### Not applicable

None.

##### Boundaries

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

###### T7

```text
No serialization path emits Environment.variables: the model keeps serde skip and every page prop uses the summary projection
```

tests\/secrets\.rs

```text
cargo test --test secrets serialization
```

##### Contract tests

###### T8

```text
The stored blob stays one encrypted JSON object compatible with older rows: a merged blob and a legacy row both decode through the real consumer
```

environments\.variables blob format

src\/http\/handlers\/environments\.rs

src\/workflows\/build\_pipeline\.rs\:460

```text
entries() of a merged blob equals the model map; a legacy row decodes unchanged
```

tests\/workflows\.rs

```text
cargo test --test workflows environment
```

### S3

#### Targets

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

```text
settings tab renders the new per-key environment component
```

src\/http\/handlers\/repositories\.rs

Extend

```text
show passes the environments summary projection instead of raw models
```

tests\/repositories\.rs

#### Verification

```text
npm run types:check
cargo test --test repositories
```

#### Supports

tests\/e2e\/core\-loop\.mjs

None.

None.

#### Public oracle

```text
An admin opens the repository settings tab of a repository with one environment holding two keys
```

```text
Each environment lists its variable names with a secret/plain indicator and last-updated metadata, plus add-key, set/rotate (write-only input), delete-key and edit-plain actions; no value appears anywhere in the response
```

```text
A value string present in the response, a missing indicator, or a non-admin seeing the controls
```

##### Promises

P2

#### Prefactoring

```text
Extract the deploy-target section of Show.tsx into resources/js/components/EnvironmentTargets.tsx
```

```text
The same form actions, ConfirmForm behavior and tab structure; existing e2e flows keep passing
```

tests\/e2e\/core\-loop\.mjs

##### Verification

```text
npm run types:check
node tests/e2e/run-all.mjs
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

ConfirmForm

resources\/js\/components\/confirm\_form\.tsx\:15

Reuse

```text
inline confirmations and errors use the existing shared form components, no new form primitives
```

can\_admin

resources\/js\/pages\/Repositories\/Show\.tsx\:735

Reuse

```text
the existing settings-tab gating pattern covers the deploy-target section
```

looks\_secret

src\/models\/environment\.rs\:69

Reuse

```text
the secret/plain indicator reuses the existing name heuristic and the stored per-key flag
```

can\_admin

src\/http\/handlers\/repositories\.rs\:213

Reuse

```text
show already computes can_admin; the environments prop becomes the summary projection beside it
```

##### Impact

page

resources\/js\/pages\/Repositories\/Show\.tsx\:624

Changed

```text
blank-textarea whole-blob editor replaced by the per-key list with add/set-rotate/delete/edit-plain actions
```

props

src\/http\/handlers\/repositories\.rs\:317

Changed

```text
environments prop becomes the summary projection
```

##### Agreement

None.

##### Not applicable

agreement

```text
The Inertia props contract between repositories::show and Show.tsx is one deployable changed in the same commit; no persisted or wire data outlives the producer, so no separate agreement record beyond the S2 blob contract
```

architectural_tests

```text
No new structural rule: rendering is gated by the existing can_admin pattern and covered by the feature and e2e tests
```

contract_tests

```text
UI-only slice inside one deployable; the persisted contract it touches (the blob) is covered by the S2 contract test
```

##### Boundaries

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

src\/workflows\/build\_pipeline\.rs

Extend

```text
stream/stored step output routes through Redactor; job_envs feeds the repository secret list
```

src\/jobs\/console\_run\.rs

Extend

```text
console stream, stored row and error string masked
```

src\/workflows\/agent\_session\.rs

Extend

```text
session lines masked at record and broadcast; agent_run result/error masked at write
```

src\/http\/handlers\/search\.rs

Extend

```text
excerpts re-masked after the SQL select as defense in depth
```

src\/actions\/record\_journey\.rs

Extend

```text
record_event masks summaries centrally
```

tests\/secrets\.rs

Extend

```text
echo-a-secret tests per surface
```

src\/support\/mod\.rs

Extend

```text
declares the new redaction module (src/support/redaction.rs) that hosts Redactor
```

tests\/secrets\.rs

#### Verification

```text
cargo test --test secrets
cargo test --test workflows masking
```

#### Supports

tests\/workflows\.rs

None.

None.

#### Public oracle

```text
A known secret value is echoed through a build step, an agent tool result, a console command and a search query in a repository whose environment holds it
```

```text
Every stored row and every HTTP or broadcast payload shows [redacted] instead of the value; provider keys, git tokens and mirror tokens never appear; short or empty secret values do not blank the text
```

```text
The raw value appears in any DB row, response or broadcast payload
```

##### Promises

P3

#### Prefactoring

```text
Move mask_secrets from build_pipeline.rs:1028 into src/support/redaction.rs as Redactor and route every surface through it
```

```text
Existing build-step masking behavior, the [redacted] token, and the existing masking tests
```

tests\/workflows\.rs

##### Verification

```text
cargo test --test workflows masking
cargo test --test secrets
```

#### Records

##### Decisions

None.

##### Constraints

None.

##### Reuse

mask\_secrets

src\/workflows\/build\_pipeline\.rs\:1028

Extend

```text
the existing masking logic moves into Redactor unchanged in behavior (longest-first, skip empty, [redacted] token) and gains the 4-byte minimum
```

job\_envs

src\/workflows\/build\_pipeline\.rs\:450

Reuse

```text
the per-job secret list becomes the repository-wide list feeding Redactor::for_repository
```

secrets

src\/models\/environment\.rs\:61

Reuse

```text
secret-flagged values of every environment are the core of the redactor needle list
```

refusal

src\/support\/mod\.rs\:6

Extend

```text
the support module gains pub mod redaction next to the existing refusal module
```

ConsoleRunJob

src\/jobs\/console\_run\.rs\:14

Extend

```text
the job keeps its streaming shape; masking is added per chunk and before persist
```

record

src\/workflows\/agent\_session\.rs\:499

Extend

```text
record() keeps its insert+broadcast shape with masking added
```

show

src\/http\/handlers\/search\.rs\:66

Extend

```text
the three hit queries are unchanged; excerpts are re-masked after select
```

record\_event

src\/actions\/record\_journey\.rs\:40

Extend

```text
record_event keeps its insert+notify shape with the summary masked centrally
```

common

tests\/secrets\.rs\:5

Extend

```text
echo-a-secret tests extend the existing secrets test file
```

##### Impact

workflow

src\/workflows\/build\_pipeline\.rs\:827

Changed

```text
stream masks via the shared Redactor instead of the local fn
```

job

src\/jobs\/console\_run\.rs\:44

Changed

```text
each chunk is masked before broadcast and the accumulated output and failure message before persist
```

workflow

src\/workflows\/agent\_session\.rs\:499

Changed

```text
record() masks content before insert and broadcast; failed() masks the stored result
```

handler

src\/http\/handlers\/search\.rs\:139

Changed

```text
session/log/console excerpts are masked after select
```

action

src\/actions\/record\_journey\.rs\:37

Changed

```text
record_event masks the summary with the repository Redactor before insert and mail
```

module

src\/support\/mod\.rs\:1

Changed

```text
support gains the redaction module hosting Redactor
```

test

tests\/secrets\.rs\:5

Changed

```text
echo-a-secret tests added per surface plus provider/git/mirror token absence
```

##### Agreement

redact\-before\-persist on all command\/tool\/log text surfaces

src\/support\/redaction\.rs

Producer

Migrated

```text
build_pipeline, console_run, agent_session now persist only masked text; the needles come from Redactor::for_repository
```

redact\-before\-persist on all command\/tool\/log text surfaces

src\/support\/redaction\.rs

Consumer

UnchangedCompatible

```text
search, Builds/Show, agent_runs and history pages read the same columns; they now receive masked text, and search re-masks excerpts
```

##### Not applicable

None.

##### Boundaries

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

###### T1

```text
Every persist site of command/tool/log text (build step stream+row, console stream+row+error, session lines, agent_run result, journey summary, search excerpt) applies the Redactor before storing or sending
```

tests\/secrets\.rs

```text
cargo test --test secrets
```

##### Contract tests

###### T2

```text
A known secret echoed through build step, agent tool result, console command and search is absent from every DB row and HTTP/broadcast payload
```

masked text rows\: build\_steps\.output\, console\_runs\.output\, agent\_session\_lines\.content\, agent\_runs\.result

build\_pipeline\.rs\, console\_run\.rs\, agent\_session\.rs

search\.rs and the Inertia pages

```text
O1/O4 scans: raw value absent from rows and responses
```

tests\/secrets\.rs

```text
cargo test --test secrets redaction
```

### S5

#### Targets

src\/http\/handlers\/environments\.rs

Extend

```text
key-level journey events on every mutation
```

tests\/history\.rs

Extend

```text
environment.* audit event tests
```

tests\/history\.rs

#### Verification

```text
cargo test --test history environment
cargo test --test notifications
```

#### Supports

tests\/notifications\.rs

None.

None.

#### Public oracle

```text
An admin creates an environment, adds a key, rotates it, deletes it, then retires the environment
```

```text
The repository history shows environment.added, environment.key.added, environment.key.rotated, environment.key.deleted and environment.retired, each with actor and time and names/counts only
```

```text
A missing event, a missing actor/time, or any value appearing in a summary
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

record\_journey

src\/actions\/record\_journey\.rs\:20

Reuse

```text
the existing action already writes journey_events, notifies participants and mails; only the kinds and summary texts are new
```

KIND\_GROUPS

src\/models\/journey\_event\.rs\:47

Reuse

```text
the environment. prefix already routes these events into the admin history group, so history needs no change
```

store

src\/http\/handlers\/environments\.rs\:54

Extend

```text
the handlers keep their shape and add key-level record_journey calls
```

json\_href

tests\/history\.rs\:10

Extend

```text
audit tests extend the existing history feature tests and helpers
```

##### Impact

handler

src\/http\/handlers\/environments\.rs\:79

Changed

```text
store/destroy and the per-key endpoints record key-level kinds (environment.key.added/rotated/deleted) with names/counts only
```

test

tests\/history\.rs\:10

Changed

```text
history tests assert the environment.* audit events with names/counts, actor and time
```

##### Agreement

None.

##### Not applicable

agreement

```text
Journey event consumers (history page, notifications, mail) are in the same deployable and change in the same commit; the mail body contract is covered by the S5 contract test below
```

architectural_tests

```text
No new structural rule: the existing KIND_GROUPS prefix already classifies environment.* events; existing history tests are the oracle
```

prefactoring

```text
Events are recorded inline through the existing record_journey action; no structural move is needed
```

##### Boundaries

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

###### T3

```text
Journey events and notification mails for environment changes carry names/counts, actor and time only — never a value
```

JourneyEvent\.summary text flowing to history page\, notifications and NotificationMail

src\/http\/handlers\/environments\.rs

src\/http\/handlers\/history\.rs\, notifications\.rs\, mail

```text
O3 rendered events plus mail body contain no secret value (O1 scan)
```

tests\/notifications\.rs

```text
cargo test --test notifications
```

### S6

#### Targets

src\/workflows\/build\_pipeline\.rs

Extend

```text
job_envs delivery semantics preserved; redaction of step output extended via Redactor
```

tests\/workflows\.rs

Extend

```text
environment_vars delivery and deploy-gate preservation tests
```

tests\/workflows\.rs

#### Verification

```text
cargo test --test workflows
cargo test --test approvals
```

#### Supports

tests\/approvals\.rs

None.

None.

#### Public oracle

```text
A workflow run where a normal job names environment_vars and a deploy job names environment
```

```text
The normal job's steps receive the ENV_* values; the deploy job stays pending until a person approves; values reach only the child job processes and never appear in logs
```

```text
ENV_* missing in the job, the deploy running without approval, or a value present in any log row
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

job\_envs

src\/workflows\/build\_pipeline\.rs\:450

Reuse

```text
ENV_* delivery to any job via environment_vars and to deploy jobs via environment is unchanged; only the secret list feeds the Redactor
```

into\_job\_plans

src\/workflows\/definition\.rs\:411

Reuse

```text
deploy jobs still run only on the default branch after CI passes and still wait for a person decision in build_deploy_approvals.rs
```

a\_plain\_job\_can\_use\_an\_environment\_and\_mark\_a\_secret

tests\/workflows\.rs\:1664

Extend

```text
env delivery and masking tests extend the existing workflow tests
```

##### Impact

workflow

src\/workflows\/build\_pipeline\.rs\:440

Changed

```text
env delivery logic unchanged; step output masking now uses the repository Redactor (S4)
```

workflow\-definition

src\/workflows\/definition\.rs\:370

UnchangedCompatible

```text
JobPlan environment/environment_vars semantics and the deploy gate are untouched by this feature
```

handler

src\/http\/handlers\/build\_deploy\_approvals\.rs

UnchangedCompatible

```text
the approval gate handler is untouched; preservation is verified by tests
```

test

tests\/workflows\.rs\:1664

Changed

```text
tests assert ENV_* delivery for environment_vars jobs and the preserved deploy approval gate
```

##### Agreement

None.

##### Not applicable

agreement

```text
JobPlan env delivery is in-memory within one deployable changed in the same commit; the persisted contract it reads (the environment blob) is covered by the S2 agreement records
```

prefactoring

```text
Preservation slice: no structural change; the existing workflow and approval tests are the oracle
```

##### Boundaries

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

###### T4

```text
A deploy job with environment waits for a person's approval and runs only on the default branch; any job with environment_vars receives its ENV_* values
```

tests\/approvals\.rs

```text
cargo test --test approvals deploy
```

##### Contract tests

###### T5

```text
Values pass only to the child job processes as ENV_*/inputs, never into logs or other jobs' environments
```

process environment delivery to job steps

src\/workflows\/build\_pipeline\.rs job\_envs

job step child processes

```text
step output shows the ENV_* values set for its own job; deploy gate holds; masked output contains no value
```

tests\/workflows\.rs

```text
cargo test --test workflows environment
```

## ADRs

- 005 Admin\-only environment management with per\-key\, write\-only merge — Proposed
- 006 One shared Redactor applied before persisting and before returning on every text surface — Proposed
- 007 Audit environment changes through the existing journey events\, names and counts only — Proposed
- 008 Serialize per\-key merges with a row lock inside one transaction\; no formal state model — Proposed
