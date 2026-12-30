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
