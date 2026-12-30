# Acceptance brief: secrets\-redaction

## Slices

### S1

##### Covers

P1

```text
A write-role (non-admin) member posts a new environment (name plus variables) to POST /repositories/{id}/environments
```

```text
HTTP 403 with no environment row created and no history event recorded for the repository
```

```text
RED observed with cargo test --test secrets (exit 101, 3 failed of 5, 0 setup failures): assertion expected status 403 Forbidden, got 302 Found, so the write member create was accepted
```

##### Disposition

Tested

tests\/secrets\.rs

a\_write\_member\_cannot\_create\_an\_environment\_and\_nothing\_is\_recorded

```text
a blanket 403 that also refuses the owner would still pass this row; ruled out by the owner create in the retire test and the owner can_admin=true page assertions
```

###### Obligations


##### Covers

P1

```text
A write-role (non-admin) member deletes an existing environment by name at DELETE /repositories/{id}/environments
```

```text
HTTP 403; the environment row and its stored variables stay unchanged and no new history event is recorded
```

```text
RED observed with cargo test --test secrets (exit 101, 3 failed of 5, 0 setup failures): assertion expected status 403 Forbidden, got 302 Found, so the write member retire was accepted
```

##### Disposition

Tested

tests\/secrets\.rs

a\_write\_member\_cannot\_retire\_an\_environment\_and\_the\_target\_stays\_on\_record

```text
a 403 that still deleted or rewrote the row would fail the row and variable assertions; a blanket 403 for all roles would still pass here and is ruled out by the owner create in the same test
```

###### Obligations


##### Covers

P1

```text
A write-role (non-admin) member opens the repository page and the workflow builder (GET /repositories/{id} and GET /repositories/{id}/workflows/new); the owner opens both as the positive control
```

```text
the member pages key the deploy-target controls and the deploy-gate field on admin rights: can_write true with can_admin false on the repository page, can_admin false on the builder page; the owner pages show can_admin true
```

```text
RED observed with cargo test --test secrets (exit 101, 3 failed of 5, 0 setup failures): Workflows/New has no can_admin prop (expected false) while Repositories/Show already reports can_write true and can_admin false for the member
```

##### Disposition

Tested

tests\/secrets\.rs

a\_write\_member\_is\_not\_offered\_the\_deploy\_target\_or\_deploy\_gate\_controls

```text
page data cannot observe rendered pixels (declared lacuna for E1): a UI that still rendered the controls for the member while the prop reads false would still pass this row
```

###### Obligations


### S2

##### Covers

P2

```text
An admin posts one new key to an existing environment holding two other keys (one plain, one secret) through the public environment form
```

```text
Only the posted key is added; both other keys keep their exact value and secret flag; the stored blob stays one encrypted JSON object written in the per-key object form
```

```text
RED observed with the declared merge filter run: exit 101, 9 failed of 10 merge tests, 0 setup failures; the update replaced the whole blob so both sibling keys were missing after the post
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_of\_one\_posted\_key\_keeps\_every\_other\_key

```text
A merge that re-encrypts the same entries in a different byte order would still pass, because equality is asserted on the decrypted entries and the JSON object shape, not on encrypted bytes
```

###### Obligations


##### Covers

P2

```text
An admin submits an empty value (a blank save, and a single key with no value) to an existing environment holding two keys
```

```text
The submit succeeds as a no-op: the stored blob is identical afterwards and every existing key is untouched
```

```text
RED observed on the declared merge-filtered run of the secrets suite: exit 101, the empty submit rewrote the stored blob to an empty object so both keys were wiped
```

##### Disposition

Tested

tests\/secrets\.rs

an\_empty\_merge\_submit\_changes\_nothing

```text
A no-op that re-encrypts the identical entries under a fresh ciphertext would still pass, because equality is asserted on the decrypted blob, not the encrypted bytes
```

###### Obligations


##### Covers

P2

```text
An admin posts a key whose name is outside the environment-variable format (a hyphen, a leading digit, a space, 65 characters) to an existing environment
```

```text
Each name is refused with a reason in the response and the stored blob stays byte-identical with every key untouched
```

```text
RED observed on the declared merge-filtered run of the secrets suite: exit 101, the invalid names were accepted with a redirect instead of a refusal, so the blob was replaced
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_refuses\_key\_names\_outside\_the\_env\_var\_format

```text
A refusal that changed the stored blob while returning the refusal status would still pass the status assertion alone; it is ruled out by the byte-identical blob and entry assertions in the same test
```

###### Obligations


##### Covers

P2

```text
An admin posts keys named with a plain word, an underscore-leading name, and a 64-character name to an empty environment
```

```text
All three names are accepted and stored under their exact names with their values
```

```text
GREEN observed on the full secrets suite run: exit 0 for this test; the accept side of the name format is already satisfied and stays green
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_accepts\_names\_in\_the\_env\_var\_format

None.

###### Obligations


##### Covers

P2

```text
An admin adds a key whose name already exists in the environment through the per-key add action
```

```text
The add is refused with a reason in the response; the stored blob stays byte-identical and the existing key is neither rotated nor removed
```

```text
RED observed on the declared merge-filtered run of the secrets suite: exit 101, the per-key add endpoint does not exist yet so the response was a not-found instead of the refusal
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_refuses\_adding\_a\_key\_that\_already\_exists

```text
A duplicate add that rotated the value while refusing would still pass the status assertion; it is ruled out by the byte-identical blob assertion in the same test
```

###### Obligations


##### Covers

P2

```text
An admin posts a new value for one existing secret key of an environment holding another plain key
```

```text
Only that key's value changes and it keeps its secret flag; the sibling key keeps its exact value and flag and no key is added or removed
```

```text
RED observed on the declared merge-filtered run of the secrets suite: exit 101, the update replaced the whole blob so the sibling plain key was gone after the rotation
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_rotates\_only\_the\_posted\_key

```text
A rotation that also re-flagged the sibling as secret would still pass the sibling value assertion; it is ruled out by the flag comparison in the same test
```

###### Obligations


##### Covers

P2

```text
An admin deletes one named key of an environment holding two keys through the per-key delete action
```

```text
Only the named key is removed; the other key keeps its exact value and secret flag
```

```text
RED observed on the declared merge-filtered run of the secrets suite: exit 101, the per-key delete endpoint does not exist yet so the response was a not-found instead of the success redirect
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_deletes\_only\_the\_named\_key

```text
A delete that removed the sibling too would still pass the redirect assertion; it is ruled out by the surviving sibling entry assertion in the same test
```

###### Obligations


##### Covers

P1

```text
A write-role (non-admin) member adds a key to an existing environment through the per-key add action
```

```text
HTTP 403 with the stored blob unchanged and no history event recorded
```

```text
RED observed on the declared merge-filtered run of the secrets suite: exit 101, the per-key add endpoint does not exist yet so the response was a not-found instead of the forbidden refusal
```

##### Disposition

Tested

tests\/secrets\.rs

a\_write\_member\_cannot\_merge\_a\_key\_and\_nothing\_is\_recorded

```text
A blanket 403 for every role would still pass this row; it is ruled out by the owner-side add and merge tests in this slice that must keep succeeding
```

###### Obligations

None.

##### Covers

P2

```text
An environment holding a secret value is serialized and its repository page is fetched by the owner
```

```text
No serialized form and no page response contains the stored value; the model skips the stored variables
```

```text
GREEN observed on the declared serialization-filtered run of the secrets suite: this test passed; the skip already holds and is preserved
```

##### Disposition

Tested

tests\/secrets\.rs

serialization\_never\_emits\_the\_stored\_values

None.

###### Obligations


##### Covers

P2

```text
The owner opens the repository page of an environment holding a plain and a secret key
```

```text
The page data lists each key's name with its secret or plain flag but never any value
```

```text
RED observed on the declared serialization-filtered run of the secrets suite: exit 101, the page data names the environment but not its keys, so the per-key summary projection is not in place yet; the no-value half already holds
```

##### Disposition

Tested

tests\/secrets\.rs

serialization\_lists\_key\_names\_and\_flags\_but\_never\_values

```text
A page that listed key names but also leaked a value would still pass the name assertions; it is ruled out by the value-absence assertions in the same test
```

###### Obligations


##### Covers

P2

```text
A job runs against an environment stored in the encrypted single-blob form while the deploy and plain-job environment tests exercise the real consumer of the blob
```

```text
The real consumer decodes the stored blob exactly as before: the deploy records what is live, the plain job receives the environment values, and the secret value is masked in the step output while the plain value is kept
```

```text
GREEN observed on the declared environment-filtered run of the workflows suite: 2 passed, 0 failed; the consumer compatibility and the mask core are preserved obligations, not new RED
```

##### Disposition

Tested

tests\/workflows\.rs

a\_plain\_job\_can\_use\_an\_environment\_and\_mark\_a\_secret

```text
A consumer that decoded only the new object form would still pass the mask assertion; it is ruled out by the sibling deploy test in the same run that reads the environment through the gate
```

###### Obligations



##### Covers

P2

```text
An admin posts one key to an existing environment holding two other keys, then an empty value, an invalid name and a duplicate name (slice public oracle)
```

```text
Only the posted key is added or rotated; the other keys' entries are identical; the empty submit is a no-op; invalid and duplicate names are refused with a reason; the blob stays one encrypted JSON object readable by older readers
```

```text
RED observed across the declared runs: the merge-filtered secrets run failed 9 of 10 with assertion failures showing sibling keys wiped, the empty submit wiping the blob, invalid names accepted, and the per-key endpoints missing; the serialization-filtered run failed the summary-projection test; the workflows environment run stayed green; no setup or collection failures
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_of\_one\_posted\_key\_keeps\_every\_other\_key

None.

###### Obligations






##### Covers

P2

```text
An admin merges one key named outside the credential-name heuristic into an environment whose row was stored in the older plain-string form
```

```text
The legacy entries still decode exactly (names still decide their secret flag), the posted plain-named key is added with flag false, and the stored blob stays one encrypted JSON object
```

```text
RED observed on the re-run merge-filtered secrets run after the review fix: exit 101, the merge replaced the blob so both legacy entries were missing (left None, expected the legacy entries); the posted key's plain-flag expectation is now consistent with the approved marking rules
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_keeps\_a\_legacy\_plain\_row\_readable

```text
A merge that kept the legacy names but rewrote their values would still pass the object-form assertion; it is ruled out by the full entry comparison in the same test
```

###### Obligations


##### Covers

P2

```text
Two key posts for different plain-named keys race concurrently against the same environment holding two keys
```

```text
Both posts land: all four keys are present afterwards with the plain-named posts stored with flag false, and the two pre-existing keys are untouched, so no update is lost
```

```text
RED observed on the re-run merge-filtered secrets run after the review fix: exit 101, the last writer won and one concurrent key was missing (left None, expected its value with flag false); no flag mismatch remains
```

##### Disposition

Tested

tests\/secrets\.rs

concurrent\_merges\_lose\_no\_key

```text
A serialization that dropped a pre-existing key instead of a concurrent one would still pass the concurrent-key assertions; it is ruled out by the pre-existing key assertions in the same test
```

###### Obligations


### S3

##### Covers

P2

```text
An admin opens the repository page of a repository with one environment holding two keys (one plain, one marked secret)
```

```text
The page data lists each variable name with its secret/plain indicator and last-updated metadata, and no value appears anywhere in the response
```

```text
GREEN observed with the declared command (docker cargo test --test repositories, exit 0, 20 passed of 20, 0 failed, 0 setup failures; npm run types:check exit 0): the environments page prop already carries per-key name, masked flag and updated_at, and neither stored value string occurs in the response body — the handler half of the contract arrived with the shared write-only summary projection
```

##### Disposition

Tested

tests\/repositories\.rs

the\_repository\_page\_lists\_each\_environment\_key\_with\_its\_indicator\_and\_last\_update\_but\_never\_a\_value

```text
a prop that serialized the raw model would fail the exact three-field key check, and a value leaked through any non-environments prop is still caught by the whole-body dont-see scan
```

###### Obligations

None.

##### Covers

P2

```text
A write-role (non-admin) member opens the repository page of a repository with one environment holding two keys; the owner opens the same page as the positive control
```

```text
The member's page data reads can_admin false while can_write stays true (the environment management controls are keyed off admin rights), the owner's page reads can_admin true, and no stored value appears in either response
```

```text
GREEN observed with the declared command (docker cargo test --test repositories, exit 0, 20 passed of 20 including this test, 0 setup failures): can_admin false for the write member with can_write true, can_admin true for the owner, and neither value string in either response body
```

##### Disposition

Tested

tests\/repositories\.rs

a\_write\_member\_opening\_the\_repository\_page\_is\_not\_offered\_the\_environment\_controls

```text
page data cannot observe rendered pixels (declared lacuna): a UI that still rendered the controls for the member while the prop reads false would pass this row
```

###### Obligations

None.

##### Covers

P2

```text
An admin adds one key through the per-key add action on a repository page environment already holding two keys, then reopens the repository page
```

```text
The page lists all three key names with their indicators and last-updated stamps, and none of the three stored values appears anywhere in the response
```

```text
GREEN observed with the declared command (docker cargo test --test repositories, exit 0, 20 passed of 20 including this test, 0 setup failures): after the per-key add the page lists three keys with the new key's indicator and updated_at, and no value string occurs in the response body
```

##### Disposition

Tested

tests\/repositories\.rs

a\_key\_added\_through\_the\_per\_key\_action\_appears\_in\_the\_page\_listing\_without\_its\_value

```text
a listing that showed the added key's name but dropped a sibling's indicator would still pass the count check alone; it is ruled out by the per-key structure check in the main listing row
```

###### Obligations


##### Covers

P2

```text
An admin opens the deploy-targets tab of the repository page in a browser and manages an environment's two keys through the offered actions: add-key, set/rotate (write-only input), edit-plain, delete-key with confirm
```

```text
Each key is listed with its name, secret/plain badge and last-updated stamp; the per-key action forms posting to the key endpoints are offered; the whole-blob variables textarea is gone; no stored value is ever rendered
```

```text
RED observed against a live server (BASE_URL=http://localhost:8000 CHROME_PATH=/usr/bin/google-chrome node tests/e2e/core-loop.mjs, exit 1): fails at the new deploy-target step with 'the deploy-target editor is still the whole-blob variables textarea' — no /environments/key/* action forms are rendered either, while the page-data half (names, indicator, no values) is already green under the declared cargo command
```

##### Disposition

Tested

tests\/e2e\/core\-loop\.mjs

deploy targets list each key with its indicator and last update\, and manage keys one at a time

```text
the browser oracle reads the rendered DOM, so a component that keeps key names only in the embedded page JSON while rendering the old editor still fails here; the HTTP rows alone would pass it (rendered-pixel lacuna closed by this row)
```

###### Obligations

None.

### S4

##### Covers

P3

```text
A known secret value held by the repository's production environment is echoed through a console command in a change request worktree
```

```text
The stored console row (command and output), the history summary, the files page and the history page show [redacted] and never the raw value
```

```text
RED observed: the raw value is stored on the console row and in the history summary and shown on the files page
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_masks\_a\_known\_secret\_echoed\_through\_a\_console\_command

```text
the live console broadcast chunk carries the raw value while every stored row and page is masked, because the broadcast payload is not observable through the public port
```

###### Obligations



##### Covers

P3

```text
A known secret held by the repository's environment is echoed back by an agent tool result and repeated in the agent's final answer
```

```text
Every stored session line and the stored run result show [redacted] instead of the raw value, and the session page never contains it
```

```text
RED observed: the tool-result session line and the run result store the raw value
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_masks\_a\_known\_secret\_echoed\_through\_an\_agent\_tool\_result

```text
the live session broadcast carries the raw value while every stored row and page is masked, because the broadcast payload is not observable through the public port
```

###### Obligations



##### Covers

P3

```text
A known secret echoed through a console command is found again through the repository search box
```

```text
The search result excerpt shows [redacted] and the response never contains the raw value
```

```text
RED observed: the console excerpt in the search response shows the raw value
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_masks\_a\_known\_secret\_in\_search\_results

```text
the search page masks excerpts only at render time while the underlying stored row keeps the raw value, as long as the response itself is clean
```

###### Obligations


##### Covers

P3

```text
A console row stored before redaction existed still holds the raw secret in its output, and the search box finds it
```

```text
The search excerpt re-masks the legacy row and shows [redacted], and the response never contains the raw value
```

```text
RED observed: the legacy row's excerpt in the search response shows the raw value
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_re\_masks\_a\_legacy\_unmasked\_row\_in\_search\_excerpts

```text
the legacy database row itself keeps the raw value and only the returned excerpt is masked, which is the declared defense-in-depth scope
```

###### Obligations


##### Covers

P3

```text
A build step echoes a secret value shorter than four bytes delivered through its environment
```

```text
The stored step output keeps the short value and the surrounding text unchanged, with no [redacted] blanket masking
```

```text
RED observed: the current masking replaces the three-byte value, blanketing the text
```

##### Disposition

Tested

tests\/workflows\.rs

masking\_ignores\_a\_secret\_shorter\_than\_four\_bytes\_in\_a\_build\_step

```text
a masker that treats every non-empty secret as a needle, masking the three-byte value everywhere it appears
```

###### Obligations


##### Covers

P3

```text
A console command echoes a secret value shorter than four bytes stored in the repository's environment
```

```text
The stored console output keeps the short value and all ordinary text, with no [redacted]
```

```text
GREEN guard: the console surface currently stores text unmasked, so the short value survives; the test pins the no-blanketing law against over-masking
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_keeps\_a\_short\_secret\_value\_from\_blanketing\_the\_text

```text
a redactor that uses the three-byte value as a needle and replaces every occurrence in the output
```

###### Obligations


##### Covers

P3

```text
A build step in a job that names no environment echoes a secret held by another environment of the same repository
```

```text
The stored step output and the run page show [redacted] while the surrounding text survives, and never the raw value
```

```text
RED observed: the step output stores the raw value because only the job's own environment feeds today's masking
```

##### Disposition

Tested

tests\/workflows\.rs

masking\_covers\_a\_secret\_held\_by\_another\_environment\_of\_the\_repository

```text
the step output is masked only when the secret also arrives as an environment variable of that job
```

###### Obligations



##### Covers

P3

```text
A console command runs ordinary output while the repository holds a legacy environment entry whose secret value is empty
```

```text
The stored console output is unchanged, with no [redacted] inserted anywhere
```

```text
GREEN guard: an empty secret value is already skipped by today's masking; the test pins the law against an empty-needle masker that would insert the mask between every character
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_treats\_an\_empty\_secret\_value\_as\_no\_needle

```text
a masker that treats the empty string as a needle and blanks the whole output
```

###### Obligations


##### Covers

P3

```text
A console command echoes the environment secret, the mirror token configured through the mirror form, and the provider key configured on the dispatching account, all at once
```

```text
The stored console output shows [redacted] for each of the three values and never contains any of them raw
```

```text
RED observed: all three values are stored raw in the console output
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_masks\_mirror\_and\_provider\_tokens\_echoed\_through\_a\_console\_command

```text
the live console broadcast chunk carries the credentials raw while the stored row is masked, because the broadcast payload is not observable through the public port
```

###### Obligations


##### Covers

P3

```text
A git access token is minted through the settings port and ordinary console activity runs afterwards
```

```text
The account stores only the token's SHA-256 hash, the plain token appears only in the one-shot flash, and no console row or history summary contains the raw token
```

```text
GREEN guard: the token is never stored raw today; the test pins the hash-only storage and the log scan against a regression
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_never\_stores\_a\_git\_token\_raw

```text
a git token pasted into a console command is not masked, because only its hash is stored and the raw value is never a needle — the accepted documented limit
```

###### Obligations


##### Covers

P3

```text
EXAMINE round 0 finding E3 (F483-F487): with a current secret held in the repository's production environment, a variables submit with a malformed line quoting the secret — a line with no '=' and an invalid key-name line — is refused by the environments endpoint
```

```text
The 409 response's error message shows [redacted] where the secret was quoted and never contains the raw value, and the stored blob stays untouched
```

```text
RED observed in docker: the 409 error page prop error.message quotes the raw canary verbatim ("NOEQUALS-canary-token-..." has no '='), matching the live E3 observation
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_masks\_a\_known\_secret\_in\_a\_refused\_variables\_submit

```text
the refusal is rewritten to a generic message that drops the quoted line entirely, as long as the raw value never appears in the response
```

###### Obligations


##### Covers

P3

```text
EXAMINE round 0 finding E3 (F483-F487): the per-key add and set endpoints are posted an invalid key name that quotes the repository's current secret value
```

```text
Each 409 response's error message shows [redacted] where the secret was quoted and never contains the raw value, and the stored blob stays untouched
```

```text
RED observed in docker: the 409 error page quotes the raw canary inside the refused key name, matching the live E3 observation for invalid-name input
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_masks\_a\_known\_secret\_in\_a\_refused\_per\_key\_submit

```text
the refusal is rewritten to a generic message that drops the quoted key name entirely, as long as the raw value never appears in the response
```

###### Obligations


### S5

##### Covers

P4

```text
An admin creates an environment, adds a key, rotates it, deletes it, then retires the environment
```

```text
The repository history shows environment.added, environment.key.added, environment.key.rotated, environment.key.deleted and environment.retired, each with actor and time and names/counts only
```

```text
RED observed for the promised events: docker cargo test --test history environment -- --test-threads=1 fails 2 of 2 environment tests because the stored kinds are environment.added, environment.updated, environment.removed (update path) and ... environment.removed on retire instead of environment.key.rotated / environment.retired; the other 8 history tests pass, so the failure is the missing promised events, not a broken fixture
```

##### Disposition

Tested

tests\/history\.rs

managing\_an\_environment\_key\_by\_key\_leaves\_a\_complete\_audit\_trail

```text
the history page listed the five events in an order different from the recorded order (the page assertions check per-row presence of kind, actor and time, not their display order)
```

###### Obligations

None.

##### Covers

P4

```text
An admin creates an environment holding a secret, adds, rotates and deletes one key, then retires it, while another member is party to the repository
```

```text
Each of the five changes notifies the member and mails them the event summary; the stored events, the rendered notifications page and the mail bodies carry names/counts, actor and time only — never a value
```

```text
GREEN on the declared command (docker cargo test --test notifications -- --test-threads=1: 7 passed, 0 failed): every mutation produced one notification and one mail for the member, each event carried actor and time, and no secret or key value appeared in any summary, the notifications page, or the mail
```

##### Disposition

Tested

tests\/notifications\.rs

environment\_change\_notifications\_and\_mails\_carry\_names\_only\_never\_a\_value

```text
the repository history page carrying a value is asserted in tests/history.rs (managing_an_environment_key_by_key_leaves_a_complete_audit_trail), not by this support row
```

###### Obligations


##### Covers

P4

```text
An admin creates an environment with two variables, posts one key to the existing environment, then retires it
```

```text
The history records the creation with the posted variable count, the per-key change on the existing environment naming the key, and the retire — each with actor and without any value
```

```text
RED observed on the declared command (docker cargo test --test history environment -- --test-threads=1): the stored kinds are environment.added, environment.updated, environment.removed — the update path records a whole-environment kind instead of the promised key-level environment.key.rotated and the retire records environment.removed instead of environment.retired; value-absence assertions pass, so only the promised kinds are missing
```

##### Disposition

Tested

tests\/history\.rs

environment\_changes\_record\_history\_without\_secret\_values

```text
a retire event with the right kind but a missing actor would be caught by the actor assertion; a summary that dropped the environment name on the retire would pass the page scan but fail the per-event name assertion only on the create row
```

###### Obligations

None.

### S6

##### Covers

P5

```text
A push on the default branch fires a workflow whose deploy job names an environment while a plain job names the same environment through environment_vars; a second push updates a non-default branch carrying the same workflow
```

```text
The run waits with a pending approval for the deploy job and its steps stay unrun; a person's approval through the public deploy approval endpoint is recorded with who decided and when, and only then the deploy runs with the secret masked in its stored output; the plain job's step output shows its environment value; the non-default branch push opens no approval gate and runs no deploy step
```

```text
GREEN observed in the declared docker run of the approvals deploy filter: 1 passed, 0 failed, 0 ignored, 3 filtered out
```

##### Disposition

Tested

tests\/approvals\.rs

a\_deploy\_job\_with\_an\_environment\_waits\_for\_a\_person\_and\_runs\_only\_on\_the\_default\_branch

```text
the deploy job's steps ran while its approval row was still pending, or an approval gate opened on the non-default branch
```

###### Obligations


##### Covers

P5

```text
A push fires a workflow where one job names an environment through environment_vars and a sibling job names no environment
```

```text
The named job's step output shows its environment values with the secret value masked; the sibling job's step output echoes both values empty, proving its child process received none of them; no stored log row of the run contains the raw secret value
```

```text
GREEN observed in the declared docker run of the workflows environment filter: 4 passed, 0 failed, 0 ignored, 30 filtered out
```

##### Disposition

Tested

tests\/workflows\.rs

environment\_values\_reach\_only\_the\_steps\_of\_the\_job\_that\_names\_the\_environment

```text
the sibling job's child process also received the environment's values, so its echoed brackets would not both be empty
```

###### Obligations


##### Covers

P5

```text
A push on the default branch fires a workflow whose deploy job targets a production environment; the owner approves the deploy through the public approval endpoint and then reads the repository page
```

```text
The run stays running at the approval gate until the owner approves; the deploy's steps then receive the environment's values with the secret masked in the stored step output; a deployment is recorded with the environment, commit and approver; the repository page shows the deployment and never any variable value
```

```text
GREEN observed in the declared docker runs of the full workflows file and the environment filter: 34 passed and 4 passed respectively, 0 failed in each
```

##### Disposition

Tested

tests\/workflows\.rs

a\_deploy\_against\_its\_environment\_records\_what\_is\_live

```text
the deploy ran before the person's approval, or the raw secret value appeared in the stored step output or on the repository page
```

###### Obligations


##### Covers

P2

```text
An admin adds a key whose name already exists in the environment
```

```text
The add is refused with a reason and the stored blob stays byte-identical
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_refuses\_adding\_a\_key\_that\_already\_exists

```text
the duplicate add silently replaced the existing value
```

###### Obligations


##### Covers

P2

```text
An admin posts an empty value for one key of an existing environment
```

```text
The submit succeeds as a no-op: every stored key keeps its exact value and secret flag
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

an\_empty\_merge\_submit\_changes\_nothing

```text
the empty submit wiped or rewrote any stored key
```

###### Obligations


##### Covers

P3

```text
The repository secret list holds an empty value and a console command echoes ordinary text
```

```text
The empty value is never a mask needle: ordinary output is stored exactly as written
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_treats\_an\_empty\_secret\_value\_as\_no\_needle

```text
an empty needle blanked the whole text
```

###### Obligations


##### Covers

P2

```text
An admin merges one key into an environment stored in the older plain-string form
```

```text
The legacy row stays readable, its entries keep their values and name-derived secret flags, and the blob stays one encrypted object
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_keeps\_a\_legacy\_plain\_row\_readable

```text
a legacy row stopped parsing or its keys changed after the merge
```

###### Obligations


##### Covers

P3

```text
A build step echoes a secret value shorter than four bytes together with ordinary words
```

```text
The short value is not a mask needle: the echoed text survives unmasked in the stored step output
```

```text
GREEN observed in the declared docker run of the full workflows file: 34 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/workflows\.rs

masking\_ignores\_a\_secret\_shorter\_than\_four\_bytes\_in\_a\_build\_step

```text
a three-byte value masked all surrounding text
```

###### Obligations


##### Covers

P3

```text
Several secret values at once, an environment secret, a mirror token and a provider key, are echoed through one console command
```

```text
Every needle in the list is masked in the stored output and no raw value survives on any surface
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

redaction\_masks\_mirror\_and\_provider\_tokens\_echoed\_through\_a\_console\_command

```text
one needle sharing a prefix with another was left raw because the longer needle mask swallowed it first
```

###### Obligations


##### Covers

P2

```text
An environment row stored in the older plain-string form is decoded after a merge
```

```text
The legacy string decodes to the same entries as before and re-encrypts into the object form
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_keeps\_a\_legacy\_plain\_row\_readable

```text
a legacy row stopped decoding to its original entries
```

###### Obligations


##### Covers

P2

```text
A merged blob in the object form carries an explicit secret flag on one key
```

```text
Encrypt-then-decrypt round-trips to the same entries map and the flagged key stays secret
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_of\_one\_posted\_key\_keeps\_every\_other\_key

```text
the explicit secret flag was lost on the round trip
```

###### Obligations


##### Covers

P2

```text
A merged blob in the object form carries an entry without a flag
```

```text
The flagless entry falls back to the name heuristic on decode and round-trips unchanged
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_of\_one\_posted\_key\_keeps\_every\_other\_key

```text
a flagless entry decoded with a secret flag contrary to its name
```

###### Obligations


##### Covers

P2

```text
An admin submits the key names FOO, _X1 and a 64-character name
```

```text
All three are accepted and stored under their exact names
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_accepts\_names\_in\_the\_env\_var\_format

```text
a name inside the env-var grammar was refused
```

###### Obligations




##### Covers

P2

```text
An admin submits key names with a dash, a leading digit, a space, an empty name and a 65-character name
```

```text
Each is refused with a reason and the stored blob stays byte-identical
```

```text
GREEN observed in the docker run of the secrets suite: 25 passed, 0 failed, 0 ignored
```

##### Disposition

Tested

tests\/secrets\.rs

a\_merge\_refuses\_key\_names\_outside\_the\_env\_var\_format

```text
a name outside the env-var grammar was stored
```

###### Obligations






## Expectations

### Rows

#### E1

##### Promises

P1

```text
Only a repository admin can manage environments and their secrets. A regular member with write access who tries to create, change, or delete an environment or a secret gets a clear refusal (HTTP 403), and the management controls are not offered in the UI to anyone without admin rights.
```

```text
The oracle observes the server-enforced refusal and the data the page is built from; it does not render the browser page itself, so hidden controls are judged from the exposed page data, not from rendered pixels.
```

yes

no

None.

#### E2

##### Promises

P2

```text
Per-key secret management is safe and write-only: adding, setting or rotating, or deleting one key never wipes the other keys; an empty submit is a no-op; key names must match the environment-variable format and cannot be duplicated; and secret values are never sent back to the browser. Older encrypted secret rows keep working.
```

```text
The oracle drives the per-key endpoints and inspects stored rows and responses; it does not see the encryption keys or key management, only that pre-existing encrypted rows remain readable and intact.
```

yes

no

None.

#### E3

##### Promises

P3

```text
Secret values stay masked in every stored and displayed surface — workflow step output and streams, console runs, agent session lines, search excerpts, stored error and refusal messages, and journey/notification summaries — including provider keys, git tokens, and mirror tokens, with short or empty values handled safely. A known secret echoed through each surface must be absent from database rows and HTTP responses.
```

```text
The oracle echoes a known secret through each named surface and asserts its absence in stored rows and returned responses; it cannot inspect server memory or internal transport between services, only persisted and returned data.
```

yes

no

None.

#### E4

##### Promises

P4

```text
Environment and key changes are audited: creating an environment, adding, rotating, or deleting a key, and retiring an environment each record a history event with names and counts only, plus the actor and the time — never secret values — and these events are visible in the repository history.
```

```text
The oracle reads the recorded history events and their fields; it does not observe the originating UI action itself, only the persisted event.
```

yes

no

None.

#### E5

##### Promises

P5

```text
Job and environment delivery is preserved: any job can still be given an environment and receive its values when it runs, a deploy job that uses an environment still waits for a person's approval before it runs, and secret values are passed only to child jobs, as before.
```

```text
The oracle runs jobs and observes delivered values and the approval gate from the outside; it does not inspect queue or scheduler internals.
```

yes

no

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
e2e suite run once (nwdes examine suite e2e, kept output read at run time from the workspace scratch/suite-output): exit 1. core-loop.mjs passed every deploy-target step (add target 'production', add keys DEPLOY_HOST/API_TOKEN, per-key list with secret/plain indicators and last-updated stamps, rotate/delete keep sibling keys, no value rendered) and the code/history/change-request steps, then failed at 'a refused dispatch stays on the page with an inline message and keeps the input' (entered prompt lost on refusal, /change-requests/8). responsive-shell.mjs passed shell/a11y/membership steps then failed at /change-requests/9/files waiting for the README.md file button, browser error 'You must pass your app key when you instantiate Pusher'. Both failures are outside E1-E4 (agent-dispatch UX and reverb broadcast config).
```

```text
E1 probe (live browser driver against BASE_URL, repo 22): admin created environment 'production' with key E1_KEY; deploy tab renders add-target and per-key add/set/delete forms, lists the key name, never renders the value (set/rotate input is a password field, empty). A second user added with role 'write' (memberships.role=write): on /repositories/22, ?tab=deploys, ?tab=members and /workflows/new the page props show can_admin:false/is_admin:false and the body contains zero environment/key forms, no deploy-targets section and no deploy-gate field, not even the key name. Direct POSTs as the writer: POST /repositories/22/environments -> 403 'This action is unauthorized.', POST .../environments/key/add -> 403, key/set -> 403, key/delete -> 403, POST with _method=DELETE /environments -> 403. Afterwards environments rows for repo 22 unchanged (only 'production'), journey_events contain only the admin's events (repository.created, environment.added, environment.key.added, member.added), stored blob unchanged.
```

### E2

met

#### Observations

```text
e2e suite run once (nwdes examine suite e2e, kept output read at run time from the workspace scratch/suite-output): exit 1. core-loop.mjs passed every deploy-target step (add target 'production', add keys DEPLOY_HOST/API_TOKEN, per-key list with secret/plain indicators and last-updated stamps, rotate/delete keep sibling keys, no value rendered) and the code/history/change-request steps, then failed at 'a refused dispatch stays on the page with an inline message and keeps the input' (entered prompt lost on refusal, /change-requests/8). responsive-shell.mjs passed shell/a11y/membership steps then failed at /change-requests/9/files waiting for the README.md file button, browser error 'You must pass your app key when you instantiate Pusher'. Both failures are outside E1-E4 (agent-dispatch UX and reverb broadcast config).
```

```text
E2 probe (live browser driver, repo 23, env 'production'): keys K1=A1-secret-value-111, K2=B2-secret-value-222 added via UI. Stored blob is one Laravel-encrypted payload (single base64 JSON object) whose decrypted JSON holds per-key entries {value,secret,updated_at}; all 14 pre-existing environment rows in the DB decrypt with the app key (older rows keep working); no raw value appears in any text column of environments/console_runs/builds/build_steps/build_outputs/agent_session_lines/agent_runs/journey_events/notifications/workflow_runs/workflow_steps/mirrors/repositories. Per-key POSTs as admin: add K3 -> merged, siblings intact; empty key+value submit -> 422 'key field required' and blob byte-identical (no-op); invalid name '1bad name!' and 65-char name -> 409, blob unchanged; duplicate K1 with value 'evil-takeover' -> 409, blob unchanged, journey shows no second K1 add. Rotate K1 via key/set -> only K1 changed; delete K2 via key/delete -> only K2 removed (journey: key.added x4, key.rotated K1, key.deleted K2). GETs of deploys tab/history/dashboard/search never render any value in body or props; page props expose environments.keys with name/masked/updated_at only; set/rotate value inputs are type=password and empty; final page lists K1/K3/_X1 but not deleted K2, and no values.
```

### E3

unmet

#### Observations

```text
E3/E4 probe (live browser driver, repo 25, env 'production' holding key MY_SECRET=Zx9ExamSecret-Token-42): (a) refusal masking now works — POST key/add duplicate MY_SECRET with the secret as value -> 409, body free of the raw value; invalid name with secret value -> 409 clean; key name containing the secret -> 409 with 'redacted' in body; UI duplicate attempt shows the reason "the key MY_SECRET already exists in environment production — set or rotate it instead of adding it"; empty-value key/set leaves the stored value unchanged. (b) BUT the same secret echoed through a console command (echo console-leak:<secret>) is stored and returned RAW: console_runs.command and console_runs.output contain the raw value (rows 11-14 across repos 24/25), the console POST response body contains it, /search?q=<secret> page props console_hits[].command and [].excerpt contain it, journey_events console.command summaries quote it raw (2 rows on repo 25), and /repositories/25/history renders the raw value. DB-wide scan: console_runs=4 rows and journey_events=4 rows contain the raw secret; the environments blob stays one encrypted payload and no other table matches. Short value 'ab' echoed in the same line is kept unmasked without blanking the line. (c) E4: journey_events for repo 25 record environment.added (0 variables), environment.key.added, environment.key.rotated, environment.key.deleted, environment.retired (1 keys: MY_SECRET) — each with user_id and created_at and names/counts only — and all render on /repositories/25/history.
```

product_violation

#### Waiver

None.

### E4

met

#### Observations

```text
E3/E4 probe (live browser driver, repo 25, env 'production' holding key MY_SECRET=Zx9ExamSecret-Token-42): (a) refusal masking now works — POST key/add duplicate MY_SECRET with the secret as value -> 409, body free of the raw value; invalid name with secret value -> 409 clean; key name containing the secret -> 409 with 'redacted' in body; UI duplicate attempt shows the reason "the key MY_SECRET already exists in environment production — set or rotate it instead of adding it"; empty-value key/set leaves the stored value unchanged. (b) BUT the same secret echoed through a console command (echo console-leak:<secret>) is stored and returned RAW: console_runs.command and console_runs.output contain the raw value (rows 11-14 across repos 24/25), the console POST response body contains it, /search?q=<secret> page props console_hits[].command and [].excerpt contain it, journey_events console.command summaries quote it raw (2 rows on repo 25), and /repositories/25/history renders the raw value. DB-wide scan: console_runs=4 rows and journey_events=4 rows contain the raw secret; the environments blob stays one encrypted payload and no other table matches. Short value 'ab' echoed in the same line is kept unmasked without blanking the line. (c) E4: journey_events for repo 25 record environment.added (0 variables), environment.key.added, environment.key.rotated, environment.key.deleted, environment.retired (1 keys: MY_SECRET) — each with user_id and created_at and names/counts only — and all render on /repositories/25/history.
```

```text
e2e suite run once (nwdes examine suite e2e, kept output read at run time from the workspace scratch/suite-output): exit 1. core-loop.mjs passed every deploy-target step (add target 'production', add keys DEPLOY_HOST/API_TOKEN, per-key list with secret/plain indicators and last-updated stamps, rotate/delete keep sibling keys, no value rendered) and the code/history/change-request steps, then failed at 'a refused dispatch stays on the page with an inline message and keeps the input' (entered prompt lost on refusal, /change-requests/8). responsive-shell.mjs passed shell/a11y/membership steps then failed at /change-requests/9/files waiting for the README.md file button, browser error 'You must pass your app key when you instantiate Pusher'. Both failures are outside E1-E4 (agent-dispatch UX and reverb broadcast config).
```

### E5

met

#### Observations

```text
E5 (repo 19, workflow release.toml on main with jobs.build environment_vars=production and jobs.deploy environment=production; kiln workflow:list probe shows the runs): change/1 firing #3 succeeded and the CR landed; manual run on main (firing #4): build steps succeeded with output 'host=example.com' (ENV_PLAIN_HOST delivered) and 'token=[redacted]' (value not logged), and step 'test "" = "still-<canary>"' succeeded proving the secret value reached the child process; the deploy step stayed pending from firing start 18:50:44 until the owner POSTed /builds/4/deploy-approvals approved at 18:53:45 (deploy_approvals row user_id set), and only then ran at 18:53:46 with output 'deploying with [redacted]'; firing then passed. kiln route:list probe shows the workflow-runs and deploy-approvals routes registered.
```
