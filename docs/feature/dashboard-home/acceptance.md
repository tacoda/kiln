# Acceptance brief: dashboard\-home

## Slices

### S1

##### Covers

P1

```text
A signed-in user opens the dedicated new-repository page from the home screen
```

```text
The page renders at its own address as a focused create-and-import page, and no legacy per-line build-commands field is offered anywhere on it
```

```text
The user gets one clear page for creating or importing a repository instead of a long form embedded in the home feed
```

##### Disposition

Tested

tests\/repositories\.rs

the\_new\_repository\_page\_renders\_for\_a\_signed\_in\_user

```text
The page could render while the import section stays invisible; the browser end-to-end row covers the rendered sections
```

###### Obligations

None.

##### Covers

P1

```text
A signed-in user submits the new page create form with a name and description, leaving the starter-workflow box at its default, and sends no build commands
```

```text
The create is accepted and redirects to the new repository, whose first commit on the trunk holds the README plus the starter CI workflow file
```

```text
The user lands on a ready repository with a first commit and an editable starter CI workflow, without ever typing build commands
```

##### Disposition

Tested

tests\/repositories\.rs

users\_create\_repositories\_from\_the\_new\_page\_without\_commands

None.

###### Obligations


##### Covers

P1

```text
A signed-in user submits the create form with the starter-workflow box unchecked
```

```text
The create is accepted and its first commit on the trunk holds only the README, with no workflow file seeded
```

```text
The user can start a bare repository that begins with just a README
```

##### Disposition

Tested

tests\/repositories\.rs

a\_create\_with\_the\_starter\_workflow\_off\_seeds\_only\_the\_readme

None.

###### Obligations

None.

##### Covers

P1

```text
A signed-in user submits the import section of the new page with a name and a public repository URL, and no build commands
```

```text
The import is accepted, the remote history is cloned into a repository directory, and the import is recorded on the repository history
```

```text
The user brings an existing public repository into the kiln from the same focused page, without entering build commands
```

##### Disposition

Tested

tests\/repositories\.rs

an\_import\_from\_the\_new\_page\_needs\_no\_commands

None.

###### Obligations

None.

##### Covers

P1

```text
A signed-in user submits the create form and the seeded first commit fails
```

```text
The request is refused with a conflict and neither a repository row nor a repository directory remains
```

```text
The user sees a clear failure and their home still lists no half-created repository
```

##### Disposition

Tested

tests\/repositories\.rs

a\_failed\_create\_leaves\_no\_row\_and\_no\_directory

None.

###### Obligations


##### Covers

P1

```text
A signed-in user submits the import section with a URL that cannot be cloned
```

```text
The request is refused with a conflict and neither a repository row nor a repository directory remains
```

```text
The user sees the failed import refused and nothing left behind
```

##### Disposition

Tested

tests\/repositories\.rs

a\_failed\_import\_leaves\_nothing\_behind

None.

###### Obligations


##### Covers

P1

```text
A signed-in user submits the create form with a repository name that already exists
```

```text
The form returns with an inline error on the name field and no second repository is stored
```

```text
The user sees the name conflict explained right on the form
```

##### Disposition

Tested

tests\/repositories\.rs

a\_duplicate\_repository\_name\_is\_refused\_with\_an\_inline\_error

None.

###### Obligations

None.

##### Covers

P1

```text
In a browser, a signed-in user opens the command palette, chooses the create-a-repository entry, and submits the create form on the page it leads to
```

```text
The palette entry leads to the new repository page, which shows the create form with the starter-workflow box checked by default and an import field, and no commands field; submitting creates the repository
```

```text
The user creates a repository from the focused page reached through the palette, with no legacy commands field anywhere
```

##### Disposition

Tested

tests\/e2e\/core\-loop\.mjs

create a repository from the new page\, without build commands

None.

###### Obligations

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
On /repositories/new, a signed-in user sees a Create section with a name field, an optional description field and an 'Add a starter CI workflow' checkbox that is on by default, with no legacy per-line commands field anywhere on the page; a separate Import section on the same page offers importing an existing public repository URL.
```

```text
The oracle checks that the POST payload omits commands/mirror fields and that the handler renders Create/Import sections, but it does not see the checkbox's rendered default-on state or whether any commands-like input is actually visible on the page.
```

None.

None.

None.

#### E2

##### Promises

P1

```text
An invalid or duplicate repository name is reported inline on the form, and a failed create or import leaves no half-created repository behind in the user's lists.
```

```text
The oracle observes the 409 response and the absence of a stored row/directory at the API layer; it does not see the inline in-form error message the user reads or the absence of the failed repository in the rendered lists.
```

None.

None.

None.

#### E3

##### Promises

P1

```text
Creating from that page lands the user on the new repository whose first commit contains a README, and — when the checkbox is on — a starter CI workflow already set up and ready to edit; with the checkbox off, just the README.
```

```text
The oracle asserts the seeded first commit's contents; it does not see that a person browsing the new repository finds a clear, editable starter CI job, nor the visible post-create landing the user experiences.
```

None.

None.

None.

#### E4

##### Promises

P2

```text
On /, the user sees the dashboard shell with a heading and exactly one primary 'New repository' action leading to /repositories/new; a user with nothing yet sees an empty state explaining the three-step loop (open a change request, commit in the browser, land on passing evidence).
```

```text
The oracle checks the page payload and section order; it does not see that there is exactly one visually primary action, or how the three-step-loop empty state actually reads on screen.
```

None.

None.

None.

#### E5

##### Promises

P2

```text
Open change requests across the user's readable repositories appear next, each with title, repository, branch, state, latest check state and a link that leads to that change request.
```

```text
The oracle verifies each open change request's fields in the payload; it does not see that every row renders readably or that its link leads to the change request in the rendered page.
```

None.

None.

None.

#### E6

##### Promises

P2

```text
Then the repositories section lists each repository with name, description, open-change count and a link to the repository.
```

```text
The oracle checks the repositories payload fields; it does not see the rendered open-change count per repository or that each entry links to its repository on screen.
```

None.

None.

None.

#### E7

##### Promises

P2

```text
Finally, the most recent unread notifications appear, each linked to its target when one exists.
```

```text
The oracle checks the notification target data in the payload; it does not see that each unread notification renders as a working link to its target on screen.
```

None.

None.

None.

#### E8

##### Promises

P2

```text
The cross-repo journey feed is gone from the dashboard home — no feed on screen and none of its data behind the page.
```

```text
The oracle asserts the feed's data is absent from the page payload; it does not see the visual absence of the journey feed on the rendered home page.
```

None.

None.

None.

### Waivers

None.

## Charter

None.

## Examination

None.
