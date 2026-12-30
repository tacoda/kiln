# Product brief: git\-source\-credentials

## Request

```text
GitHub issue tacoda/kiln#18: Private sources: authenticated import and skill/plugin installation

## Outcome

Private repositories can be imported and private skill/plugin repositories installed using stored, encrypted credentials, without tokens appearing on command lines, in logs, or in errors.

## Why now

Import is public-only; skills/plugins install from git URLs without auth; review F-22/S-6 and the remaining Phase 0 "real import test" gap. Self-hosting users migrating from a private GitHub/GitLab repo hit this immediately.

## Requirements

- **Git source credentials** (per user in Settings): list of host -> token credentials (e.g. github.com) stored encrypted, values never sent back; add/replace/delete; used for HTTPS clone/fetch requests on matching hosts. Do not change per-repository mirror tokens (they stay repo-admin managed).
- **Import**: use the stored credential for matching HTTPS hosts. Pass credentials through a git credential helper/env mechanism so the token never appears in argv or logs; sanitize errors. Keep clone-to-temp-then-move cleanup and failure removal. Support public URLs unchanged. Add a real-git import test using a local repository (e.g., file:// or a local HTTP/git-daemon fixture, or an askpass check) so the import path is exercised for real, not only faked.
- **Skill/plugin install**: when installing from a private git URL, use the matching host credential; never log the URL with credentials or expose the token; clear failure messages. Test with a local git remote (or fake remote using CLI helper) to confirm auth path and cleanup.
- **SSRF/path safety**: keep host/URL validation, reject non-HTTPS credentials on unexpected schemes, and avoid leaking private IP metadata in errors; ensure installed paths stay under the configured directory and symlinks are rejected as appropriate.
- **UI**: credential management in Settings/account; import form hint when a URL host has a credential; inline errors (uses `#2`/`#6` patterns).
- Tests: credential store encrypted/not serialized; host matching; import with auth path (mock/credential helper) + cleanup; skill/plugin install with auth; no token in errors/logs.

## Acceptance criteria

- [ ] Stored host credentials authenticate private import and skill/plugin install.
- [ ] Tokens never appear in process argv, logs, errors, or props.
- [ ] Failure cleanup works; real-git import test exists.
- [ ] Standard checks pass.

## Out of scope

SSH keys/host aliases, GitHub App/OAuth flows, automatic credential refresh/expiry.

## Dependencies

Recommended after `#17` to reuse encrypted credential storage. Coordinates with `#10` (import route moved to new-repository page) and `#3`.
```

## Work

L

```text
Private repositories import and private skill/plugin installs authenticate with stored per-user host credentials, with tokens never exposed in argv, logs, errors, or props
```

### Rework

None.

## Promises

### P1

Outcome

```text
Stored per-user host credentials (encrypted at rest, values never sent back) authenticate private repository import and private skill/plugin install over HTTPS.
```

#### Amendment

None.

### P2

Outcome

```text
Tokens never appear in process argv, logs, errors, Inertia props, or the database in plaintext.
```

#### Amendment

None.

### P3

Outcome

```text
Failure cleanup works (failed import/install leaves no row or directory) and a real-git import test exercises the import path, not only a faked one.
```

#### Amendment

None.

### P4

Outcome

```text
Standard checks pass: cargo fmt/clippy/test and the frontend types:check, check and build.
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
A signed-in user manages per-host git source credentials in Settings: add/replace/delete host+token; stored encrypted, only hosts listed back on the page.
```

#### Promises

P1

P2

#### Depends on

None.

#### Slice work

M

```text
Credential store + Settings section (walking skeleton)
```

##### Rework

None.

### S2

```text
Importing a private HTTPS repository uses the stored credential for the URL's host through a git credential helper/env (never argv); errors are sanitized; cleanup on failure; public URLs unchanged; a real-git (file://) import test exists; the New page hints when the URL's host has a credential.
```

#### Promises

P1

P2

P3

#### Depends on

S1

#### Slice work

L

```text
Authenticated import
```

##### Rework

None.

### S3

```text
Installing an agent skill/plugin from a private HTTPS git URL uses the matching host credential via env helper; installed path stays under the configured directory with symlinks rejected; clear failure messages and cleanup.
```

#### Promises

P1

P2

P3

#### Depends on

S1

#### Slice work

M

```text
Authenticated skill/plugin install
```

##### Rework

None.

### S4

```text
URL/host validation hardened: only http(s) import URLs, embedded credentials in URLs rejected, non-HTTPS schemes never receive stored credentials, host matching is exact and case-insensitive, and errors never leak tokens or private-IP metadata.
```

#### Promises

P2

P3

P4

#### Depends on

S1

#### Slice work

S

```text
SSRF/path safety + error sanitization + standard checks
```

##### Rework

None.
