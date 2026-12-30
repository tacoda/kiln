# Acceptance brief: git\-source\-credentials

## Slices

### S1

##### Covers

P1

P2

```text
A signed-in user stores a git source credential on the settings page with host GitHub.COM and a secret token, then opens the settings page
```

```text
The credential is stored under the normalized host github.com, the page lists github.com and never the token value, and the raw database column is ciphertext that decrypts back to the entered token
```

```text
The user sees github.com in their git source credentials list and their token nowhere on the page or in the stored column
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

storing\_a\_host\_credential\_lists\_only\_the\_normalized\_host\_and\_never\_the\_token

```text
the token were encrypted with a key other than the app key while still decryptable in-process
```

###### Obligations




##### Covers

P1

```text
A signed-in user stores a credential for a host and then stores the same host again written in uppercase with surrounding whitespace and one trailing dot, using a different token
```

```text
Exactly one row remains for that host, the stored host is normalized, and the stored token is the second one; the settings page lists the host once and no token
```

```text
The user sees one entry for the host with the new token in effect and no duplicate
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

storing\_the\_same\_host\_again\_replaces\_the\_token\_instead\_of\_adding\_a\_row

```text
two rows were kept and only the page deduplicated the display
```

###### Obligations


##### Covers

P1

```text
A signed-in user deletes a stored host credential, naming the host in a different case
```

```text
The credential row is removed, the host disappears from the settings page list, and no token appears anywhere on the page
```

```text
The user no longer sees the host in their git source credentials list
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

deleting\_a\_host\_credential\_removes\_it\_from\_the\_store\_and\_the\_page

```text
the row were deleted but the host still listed from another source
```

###### Obligations


##### Covers

P2

```text
A signed-in user tries to store a credential whose host is a full URL with a scheme, contains embedded user and password, has a path, or is empty or has spaces
```

```text
Each attempt is refused with an inline error on the host field and no credential row is stored
```

```text
The user sees an inline error on the host field and their credential list stays empty
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_host\_that\_is\_not\_a\_bare\_host\_is\_refused\_with\_an\_inline\_error\_and\_stores\_nothing

```text
a scheme-only or path-only host were accepted while the page still rendered
```

###### Obligations


##### Covers

P2

```text
A signed-in user submits a host credential without a token
```

```text
The submission is refused with an inline error on the token field and no credential row is stored
```

```text
The user sees an inline error on the token field and nothing is saved
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_credential\_without\_a\_token\_is\_refused\_with\_an\_inline\_error\_and\_stores\_nothing

```text
an empty token were stored while the page hid it
```

###### Obligations


##### Covers

P1

P2

```text
A signed-in user stores credentials for a mixed-case host with a trailing dot and for the same host with a port
```

```text
The stored hosts are github.com and github.com:8443 as two distinct rows; the settings page lists both normalized hosts and no token
```

```text
The user sees both hosts in their list, normalized, with the port kept distinct
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

host\_matching\_normalizes\_case\_and\_one\_trailing\_dot\_but\_keeps\_ports\_distinct

```text
the port were stripped so github.com:8443 collided with github.com
```

###### Obligations


##### Covers

P1

```text
A second signed-in user opens the settings page and tries to delete the first user's stored host credential
```

```text
The second user's host list is empty and never contains the first user's host or token, and the first user's credential row remains stored
```

```text
The second user sees no credentials of the first user and cannot remove them
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

one\_users\_host\_credentials\_are\_never\_listed\_for\_or\_removed\_by\_another\_user

```text
the host names were shared across users while token values stayed hidden
```

###### Obligations



##### Covers

P2

```text
A signed-out visitor tries to store or delete a host credential and to open the settings page
```

```text
Each request is redirected to the login page and no credential row is stored
```

```text
The visitor is sent to the login page and nothing is saved
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

guests\_are\_sent\_to\_login\_when\_managing\_host\_credentials

```text
a guest could reach the handler and only the page render was blocked
```

###### Obligations


### S2

##### Covers

P1

P2

```text
A signed-in user with a stored credential for GitHub.COM. posts import_url https://github.com/tacoda/kiln-private to POST /repositories while a fake git clone records the child process argv and env
```

```text
The clone succeeds; its command line carries the per-invocation credential helper and the plain URL, the token reaches the git child only through the KILN_GIT_SOURCE_TOKEN env pair, and no argv element contains the token
```

```text
The private import succeeds and the token is visible nowhere in the process command line
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_matching\_https\_import\_host\_gets\_the\_token\_via\_credential\_helper\_and\_argv\_carries\_no\_token

```text
the token were embedded in the clone URL instead of the env, so the argv itself would expose it
```

###### Obligations




##### Covers

P2

P3

```text
A signed-in user with a stored github.com credential posts import_url https://github.com/tacoda/kiln-private while a fake clone fails with exit 128 and stderr quoting the token raw and percent-encoded plus 192.168.1.10 and 10.0.0.5
```

```text
A 409 refusal whose body contains none of the token forms or private IPs, and no repository row, repository directory or import staging directory remains
```

```text
The failed private import shows a clean error that names no secret and leaves nothing behind
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_failed\_private\_import\_returns\_an\_error\_without\_the\_token\_or\_private\_ips\_and\_leaves\_nothing\_behind

```text
the raw git output were passed through unsanitized, leaking the token and private IPs into the refusal
```

###### Obligations



##### Covers

P2

```text
A signed-in user with a stored credential for github.com posts import_url http://github.com/tacoda/kiln and then https://gitlab.com/tacoda/kiln to POST /repositories while a fake git clone records argv and env
```

```text
Both clones run with no credential env attached and no token in any argv element, and both public-style imports succeed unchanged
```

```text
Public and non-matching imports work exactly as before, with no credential sent
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

an\_import\_url\_without\_a\_matching\_https\_credential\_gets\_no\_credential\_env

```text
a credential were attached to a non-https URL or sent to a non-matching host
```

###### Obligations



##### Covers

P3

```text
A signed-in user posts import_url pointing at a local file:// bare repository fixture to POST /repositories with no process fake active
```

```text
The real git binary clones the fixture: a repository row and directory exist holding the fixture own commit and README, and the import is on the history record
```

```text
The local import really lands in kiln with the fixture history, not a faked one
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

importing\_a\_local\_file\_repository\_runs\_the\_real\_git\_import\_path

```text
the import path were only exercised by a faked git process, so a broken real clone would go unnoticed
```

###### Obligations


##### Covers

P3

```text
A signed-in user posts import_url file:///nonexistent/kiln-fixture-that-does-not-exist.git to POST /repositories with no process fake active
```

```text
A 409 from the real git failure, and no repository row, repository directory or import staging directory remains
```

```text
A failed real import leaves kiln exactly as it was
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_real\_git\_import\_failure\_leaves\_no\_row\_and\_no\_directory

```text
the failed real clone left a partial directory or row behind
```

###### Obligations


##### Covers

P2

```text
A signed-in user with a stored github.com credential posts import_url https://user:pw@github.com/tacoda/kiln-private to POST /repositories
```

```text
A validation refusal on import_url before any clone runs: no git clone is attempted and no repository row is stored
```

```text
A URL with embedded credentials is refused inline instead of being cloned with secrets in argv
```

##### Disposition

Tested

tests\/repositories\.rs

an\_import\_url\_with\_embedded\_user\_credentials\_is\_refused\_before\_any\_clone

```text
the userinfo URL were cloned as-is, putting the embedded credentials in the process argv
```

###### Obligations


##### Covers

P2

```text
A signed-in user with a stored GitHub.COM. credential opens GET /repositories/new; a second user without credentials opens the same page
```

```text
The page props carry git_source_hosts as ["github.com"] for the first user and [] for the second, host strings only, with no token anywhere in the payload
```

```text
The import form can hint that the typed URL host has a stored credential, and the token never reaches the page
```

##### Disposition

Tested

tests\/repositories\.rs

the\_new\_repository\_page\_passes\_the\_users\_git\_source\_hosts\_as\_the\_import\_hint\_prop

```text
the hosts prop also carried the token value to the browser
```

###### Obligations


### S3

##### Covers

P1

P2

```text
A signed-in user who stored a credential for github.com (saved in another case with a trailing dot) installs an agent skill named review from the private URL https://github.com/tacoda/kiln-skill-private
```

```text
The install clone runs with the per-invocation credential helper and the plain URL on its command line, the token reaches the git process only through its environment together with the normalized host, no command-line argument carries the token, the skill lands as a real directory under the configured agent-skills base, and the user's agent configuration records the skill with its credential-free source
```

```text
The user sees the private skill installed in their settings, and their token appears nowhere they can observe
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

installing\_a\_skill\_from\_a\_private\_https\_url\_uses\_the\_host\_credential\_via\_env\_and\_never\_argv

```text
the token were also put on the git command line while still present in the environment
```

###### Obligations



##### Covers

P1

P2

```text
A signed-in user with a stored credential for github.com installs an agent plugin from the private URL https://github.com/tacoda/kiln-plugin-private.git whose package manifest names it release-kit
```

```text
The install clone carries the per-invocation credential helper and the plain URL on its command line, the token reaches the git process only through its environment, no command-line argument carries the token, and the package lands as a real directory under the configured agent-plugins base under its manifest name with the manifest and instructions readable
```

```text
The user sees the private plugin installed in their settings, and their token appears nowhere they can observe
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

installing\_a\_plugin\_from\_a\_private\_https\_url\_uses\_the\_host\_credential\_and\_lands\_under\_the\_plugins\_base

```text
the token were also put on the git command line while still present in the environment
```

###### Obligations



##### Covers

P1

P2

```text
A signed-in user with a credential for github.com installs skills from http://github.com/tacoda/kiln-skill and from https://gitlab.com/tacoda/kiln-skill, neither an exact https host match for the stored credential
```

```text
Both clones run with the plain URL and no credential helper or credential environment attached, no token appears on any command line, and both installs succeed exactly as before
```

```text
The user's public skill sources keep installing exactly as before, with no credential attached
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_skill\_install\_without\_a\_matching\_https\_credential\_gets\_no\_credential\_env\_and\_behaves\_as\_before

```text
a credential environment were attached to a non-https or non-matching host clone
```

###### Obligations


##### Covers

P2

```text
A signed-in user with a credential for github.com tries to install an agent skill from https://user:pw@github.com/tacoda/kiln-skill-private, a URL with embedded user and password
```

```text
The install is refused with 422 before any git clone runs, the response does not echo the embedded credentials, and no install directory or agent config entry is left
```

```text
The user sees a refusal and learns the source URL itself must not carry credentials
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_skill\_source\_with\_embedded\_user\_credentials\_is\_refused\_before\_any\_clone

```text
a clone were attempted for the URL with embedded credentials
```

###### Obligations


##### Covers

P2

```text
A signed-in user with a credential for github.com tries to install an agent plugin from https://user:pw@github.com/tacoda/kiln-plugin-private.git, a URL with embedded user and password
```

```text
The install is refused with 422 before any git clone runs, the response does not echo the embedded credentials, and no install directory or agent config entry is left
```

```text
The user sees a refusal and learns the source URL itself must not carry credentials
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_plugin\_source\_with\_embedded\_user\_credentials\_is\_refused\_before\_any\_clone

```text
a clone were attempted for the URL with embedded credentials
```

###### Obligations


##### Covers

P2

P3

```text
A signed-in user with a credential for github.com installs a skill from https://github.com/tacoda/kiln-skill-private and the clone fails with git output quoting the token raw and percent-encoded plus private IP addresses
```

```text
The refusal is a 409 that names the source URL without credentials and contains no token in raw or percent-encoded form and no private IP address, and no install directory or agent config entry remains
```

```text
The user sees a clear failure naming the source, no secret in it, and nothing installed
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_failed\_private\_skill\_install\_returns\_a\_sanitized\_error\_and\_leaves\_no\_directory\_or\_config\_entry

```text
the raw git output with the token and private IPs were passed through unsanitized
```

###### Obligations


##### Covers

P2

P3

```text
A signed-in user with a credential for github.com installs a plugin from https://github.com/tacoda/kiln-plugin-private.git and the clone fails with git output quoting the token raw and percent-encoded plus a link-local IP address
```

```text
The refusal is a 409 that names the source URL without credentials and contains no token in raw or percent-encoded form and no private IP address, and no install directory or agent config entry remains
```

```text
The user sees a clear failure naming the source, no secret in it, and nothing installed
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_failed\_private\_plugin\_install\_returns\_a\_sanitized\_error\_and\_leaves\_no\_directory\_or\_config\_entry

```text
the raw git output with the token and private IPs were passed through unsanitized
```

###### Obligations


##### Covers

P3

```text
A signed-in user installs an agent skill named ../escape-s3 from a valid local source directory
```

```text
The install is refused with 422 and nothing appears under the user's install directory or at the install base root, and no agent config entry is recorded
```

```text
The user sees the name refused and nothing installed
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_skill\_name\_with\_a\_dotdot\_segment\_is\_refused\_and\_installs\_nothing

```text
a name with a dotdot segment were accepted and wrote outside the base
```

###### Obligations


##### Covers

P3

```text
A signed-in user installs a skill from a local source directory that contains a symlink pointing to a file outside the source
```

```text
The install is refused with 422, no install directory is left, no agent config entry is recorded, and the outside file's content appears nowhere under the install base
```

```text
The user sees the symlink source refused and nothing installed
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_skill\_source\_containing\_a\_symlink\_escape\_is\_refused\_and\_copies\_nothing

```text
the symlink were followed and the outside content copied into the install
```

###### Obligations


##### Covers

P3

```text
A signed-in user installs a skill named review from a local source while the install directory already exists as a symlink to a directory outside the configured base
```

```text
The install is refused with 422, the symlink's target outside the base is not written into, no skill file lands at the install directory, and no agent config entry is recorded
```

```text
The user sees the install refused and the outside location untouched
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

an\_install\_dir\_that\_is\_a\_symlink\_to\_outside\_the\_base\_is\_refused\_and\_the\_target\_stays\_untouched

```text
the install were written through the symlink into the outside directory
```

###### Obligations


##### Covers

P3

```text
A signed-in user installs a plugin from a private URL whose package manifest names the plugin ../escape-s3, so the manifest rename would move the install outside the configured base
```

```text
The install is refused with 422, nothing appears outside the user's directory at the install base root, and no agent config entry is recorded
```

```text
The user sees the install refused and nothing written outside their directory
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

a\_plugin\_manifest\_whose\_name\_escapes\_the\_base\_is\_refused\_and\_leaves\_nothing\_outside

```text
the manifest rename were allowed to move the package outside the base
```

###### Obligations


##### Covers

P1

P2

```text
Two signed-in users install the same private skill URL https://github.com/tacoda/kiln-skill-private; only the first user has a stored credential for github.com
```

```text
The first user's clone carries the token only in its environment with the credential helper on its command line; the second user's clone carries no credential at all; each install lands in that user's own directory under the base
```

```text
Each user gets the install in their own storage, authenticated only with their own credential
```

##### Disposition

Tested

tests\/git\_source\_credentials\.rs

another\_users\_install\_uses\_only\_their\_own\_credentials\_and\_their\_own\_install\_dir

```text
one user's stored credential were attached to another user's clone
```

###### Obligations


##### Covers

P1

P3

```text
A signed-in user installs a skill from a real local git remote, a bare repository seeded on disk, cloned by the real git binary over a file URL with no process fake
```

```text
The install succeeds into a real directory under the configured agent-skills base holding the remote's own SKILL.md, and the agent configuration records the credential-free file URL
```

```text
The user sees the skill installed from the real repository
```

##### Disposition

Tested

tests\/settings\.rs

a\_skill\_installed\_from\_a\_real\_local\_git\_remote\_lands\_under\_the\_skills\_base

```text
the real clone were skipped or faked and the install still reported success
```

###### Obligations


##### Covers

P1

P3

```text
A signed-in user installs a plugin from a real local git remote, a bare repository seeded on disk with a package manifest, cloned by the real git binary over a file URL with no process fake
```

```text
The install succeeds into a real directory under the configured agent-plugins base under the manifest name, with the manifest and instructions readable there, and the agent configuration records the credential-free file URL
```

```text
The user sees the plugin installed from the real repository
```

##### Disposition

Tested

tests\/settings\.rs

a\_plugin\_installed\_from\_a\_real\_local\_git\_remote\_lands\_under\_the\_plugins\_base

```text
the real clone were skipped or faked and the install still reported success
```

###### Obligations


##### Covers

P3

```text
A signed-in user installs a skill from a file URL pointing at a path that is not a git repository, with the real git binary and no process fake
```

```text
The install is refused with a 409 naming the source, and no install directory or agent config entry remains
```

```text
The user sees a clear refusal and nothing left behind
```

##### Disposition

Tested

tests\/settings\.rs

a\_real\_git\_failure\_installing\_a\_skill\_is\_refused\_and\_leaves\_no\_directory\_or\_config\_entry

```text
the failed real install returned a bare 500 or left its directory behind
```

###### Obligations


##### Covers

P3

```text
A signed-in user installs a plugin from a file URL pointing at a path that is not a git repository, with the real git binary and no process fake
```

```text
The install is refused with a 409 naming the source, and no install directory or agent config entry remains
```

```text
The user sees a clear refusal and nothing left behind
```

##### Disposition

Tested

tests\/settings\.rs

a\_real\_git\_failure\_installing\_a\_plugin\_is\_refused\_and\_leaves\_no\_directory\_or\_config\_entry

```text
the failed real install returned a bare 500 or left its directory behind
```

###### Obligations


## Expectations

### Rows

#### E1

##### Promises

P1

```text
As a user, I can store my host credentials once (encrypted at rest, never sent back) and have them authenticate private repository import and private skill/plugin install over HTTPS.
```

```text
No recorded user-visible evidence yet that a stored per-user host credential completes a private repository import and a private skill/plugin install over HTTPS end to end.
```

yes

None.

None.

#### E2

##### Promises

P2

```text
As a user, my token never appears in process argv, logs, error messages, Inertia props, or the database in plaintext.
```

```text
No recorded evidence yet that every surface a user or operator can observe (argv, logs, errors, Inertia props, database) is free of the plaintext token.
```

yes

None.

None.

#### E3

##### Promises

P3

```text
As a user, a failed import or install leaves no credential row and no directory behind, and the import path is exercised by a real-git import test, not only a faked one.
```

```text
No recorded evidence yet of failure cleanup (failed import/install leaves no row or directory) or of a real-git import test exercising the import path.
```

yes

None.

None.

#### E4

##### Promises

P4

```text
As a user, the standard checks pass: cargo fmt, cargo clippy, cargo test, and the frontend types:check, check and build.
```

```text
No recorded evidence yet that the project's standard checks all pass for this feature, so a user cannot yet rely on the delivered state being verified.
```

no

None.

None.

### Waivers

None.

## Charter

None.

## Examination

None.
