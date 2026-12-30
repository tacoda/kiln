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

##### Covers

P1

```text
A signed-in user submits the create form on /repositories/new with a repository name that is already taken (examine finding E2)
```

```text
The browser is sent back to /repositories/new and the re-rendered page's errors prop carries the name field's uniqueness message, so the form shows the error inline next to the name field
```

```text
Observed: the follow-up GET /repositories/new carrying the POST response cookies renders props.errors.name with 'The name has already been taken.' and the message appears in the page body
```

##### Disposition

Tested

tests\/repositories\.rs

a\_duplicate\_name\_returns\_to\_the\_new\_page\_with\_the\_error\_shown\_inline

None.

###### Obligations

None.

##### Covers

P1

```text
A signed-in user submits the create form on /repositories/new with a name that is not a simple slug, 'bad name!' (examine finding E2, format-invalid case)
```

```text
The browser is sent back to /repositories/new and the re-rendered page's errors prop carries the name field's format-invalid message, so the form shows the error inline next to the name field
```

```text
Observed: the follow-up GET /repositories/new carrying the POST response cookies renders props.errors.name with 'The name field format is invalid.' and the message appears in the page body
```

##### Disposition

Tested

tests\/repositories\.rs

an\_invalid\_name\_returns\_to\_the\_new\_page\_with\_the\_error\_shown\_inline

None.

###### Obligations

None.

### S2

##### Covers

P2

```text
A signed-in member of a repository that holds an open change request with a firing and an unread notification visits the home page
```

```text
The home page renders its sections in body order: open changes, then repositories, then unread notifications
```

```text
The returning user lands on a home whose open changes come first, then their repositories, then their unread notifications
```

##### Disposition

Tested

tests\/dashboard\.rs

a\_returning\_user\_sees\_open\_changes\_then\_repositories\_then\_unread\_notifications\_in\_that\_order

None.

###### Obligations

None.

##### Covers

P2

```text
A signed-in user who owns one repository and is a member of another visits the home page; both readable repositories hold open changes, one change has an older failed firing and a newer passing one, another change is already decided, and a repository the user cannot read holds a change of its own
```

```text
The home lists exactly the open changes of the readable repositories, each with title, repository, branch, state, a link to the change, and its newest check state; and each readable repository with name, description, open-change count, and a link; decided changes and unreadable repositories stay off
```

```text
The user sees every open change across their repositories with its latest check state and a link to it, and every repository with its open-change count
```

##### Disposition

Tested

tests\/dashboard\.rs

the\_home\_lists\_open\_changes\_with\_their\_latest\_check\_state\_and\_repositories\_with\_open\_change\_counts\_for\_an\_owner\_and\_a\_member

None.

###### Obligations


##### Covers

P2

```text
A brand-new signed-in user with no repositories, no open changes, and no notifications visits the home page
```

```text
The home page renders with the open-changes, repositories, and unread-notifications sections present but empty, and with no journey feed in the page payload
```

```text
The new user gets the empty home that explains the three-step loop and offers a new repository, with no journey feed behind it
```

##### Disposition

Tested

tests\/dashboard\.rs

a\_new\_user\_gets\_the\_home\_with\_empty\_sections\_and\_no\_journey\_feed

None.

###### Obligations

None.

##### Covers

P2

```text
A signed-in user whose repository has a recorded journey event visits the home page
```

```text
The page payload carries no journey feed and none of its entries, while the journey event itself is still recorded
```

```text
The user no longer sees the cross-repository journey feed on the home, and the record behind it is kept
```

##### Disposition

Tested

tests\/dashboard\.rs

the\_home\_carries\_no\_journey\_feed\_while\_the\_journey\_record\_itself\_is\_kept

None.

###### Obligations


##### Covers

P2

```text
A signed-in member with three unread notifications — one about a change request, one about a build, one about nothing in particular — plus one already-read notification visits the home page
```

```text
The three unread notifications appear most recent first, each linked to its target when one exists — the change request or the build — and the already-read one stays off
```

```text
The user sees their most recent unread notifications, each leading to what it is about
```

##### Disposition

Tested

tests\/dashboard\.rs

unread\_notifications\_are\_listed\_most\_recent\_first\_each\_linked\_to\_its\_target\_when\_one\_exists

```text
A notification without a target could serialize its link as an explicit null instead of omitting it
```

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

### E1

met

#### Observations

```text
Declared e2e suite (npm run test:e2e, real Chrome via CHROME_PATH, BASE_URL=http://127.0.0.1:8000) ran once against the rework candidate on a fresh DB (kiln_examine2) with own serve/queue/reverb on 127.0.0.1:8000: exit 0, kept output line '✓ core loop passed: <forwarded>/repositories/1 · change request 1' (register -> palette -> create repo on /repositories/new without commands -> open CR -> worktree edit -> commit & fire checks -> build succeeded -> land).
```

```text
E1 probe (real Chrome, signed-in user on GET /repositories/new): input[name=name] present (1), description field present (1), input[name=starter_ci] present (1) and CHECKED by default with label 'Add a starter CI workflow', zero [name=commands] inputs and no name="commands" anywhere in the page HTML, input[name=import_url] present (1) in a visible Import section alongside a visible Create section. No page errors.
```

### E2

met

#### Observations

```text
E2 probe (real Chrome, rework candidate): after creating repo 'probe1-repo-<stamp>' (landed on /repositories/2), resubmitting the SAME name on /repositories/new kept URL at /repositories/new, showed [role=alert] 'The name has already been taken.', set input[name=name] aria-invalid="true", and created no new row on / (repo link count stayed 1) and no new storage/repos directory. Invalid name 'bad name!!' showed [role=alert] 'The name field format is invalid.' with aria-invalid="true" and likewise no row/directory. A failed import (import_url=https://invalid.invalid/x/y.git) stayed on /repositories/new with an inline alert and left no new repository on / and no new storage/repos directory.
```

### E3

met

#### Observations

```text
E3 probe (real Chrome + git ls-tree on the seeded bare repo): creating with the starter-CI checkbox ON landed on /repositories/3 and its first commit (HEAD) contains exactly [.kiln/workflows/ci.toml, README.md]; the ci.toml is a clear editable starter job (name="CI", on push/change_request, comment 'Edit this file to run your real checks', jobs.build with a replaceable echo step). Creating with the checkbox OFF landed on /repositories/4 whose first commit contains only [README.md]. The repository page itself references the workflow. No page errors.
```

### E4

met

#### Observations

```text
E4/E8 probe on GET / as a fresh signed-in user (real Chrome): h1 'dashboard' with subtitle; exactly one PRIMARY 'New repository' action (ember button-styled <a href=/repositories/new>) beside the heading — the only other 'New repository' link is a small non-primary inline link inside the empty state, which reads 'Three steps and your work lands on passing evidence: 1 Open a change request 2 Commit in the browser 3 Land on passing evidence'. No 'journey' anywhere in the visible page text; page props (Inertia data-page) have keys change_requests/repositories/notifications only, no journey prop/feed.
```

### E5

met

#### Observations

```text
E5/E6/E7/E8 probe on GET / as a signed-in user owning a repo with an OPEN change request whose fired build succeeded (real Chrome, full UI loop: create repo -> open CR -> worktree edit -> commit & fire checks -> build 'succeeded'): OPEN CHANGE REQUESTS row renders '#1 <title> <repo> · change/1 | open | succeeded' (title, repository, branch, state, latest check state) and its link lands on /change-requests/2. REPOSITORIES row renders '<name> <description> 1 open change' with link /repositories/5 (name, description, open-change count, link). NOTIFICATIONS shows unread items ('firing passed', 'firing started') each rendered as a working link to its target (/builds/2). Sections render in order heading -> open change requests -> repositories -> notifications. No 'journey' in visible text; props carry no journey feed/prop — the only 'journey' string in the raw HTML is the nested journey_event descriptor inside each notification item, not a feed. No page errors.
```

### E6

met

#### Observations

```text
E5/E6/E7/E8 probe on GET / as a signed-in user owning a repo with an OPEN change request whose fired build succeeded (real Chrome, full UI loop: create repo -> open CR -> worktree edit -> commit & fire checks -> build 'succeeded'): OPEN CHANGE REQUESTS row renders '#1 <title> <repo> · change/1 | open | succeeded' (title, repository, branch, state, latest check state) and its link lands on /change-requests/2. REPOSITORIES row renders '<name> <description> 1 open change' with link /repositories/5 (name, description, open-change count, link). NOTIFICATIONS shows unread items ('firing passed', 'firing started') each rendered as a working link to its target (/builds/2). Sections render in order heading -> open change requests -> repositories -> notifications. No 'journey' in visible text; props carry no journey feed/prop — the only 'journey' string in the raw HTML is the nested journey_event descriptor inside each notification item, not a feed. No page errors.
```

### E7

met

#### Observations

```text
E5/E6/E7/E8 probe on GET / as a signed-in user owning a repo with an OPEN change request whose fired build succeeded (real Chrome, full UI loop: create repo -> open CR -> worktree edit -> commit & fire checks -> build 'succeeded'): OPEN CHANGE REQUESTS row renders '#1 <title> <repo> · change/1 | open | succeeded' (title, repository, branch, state, latest check state) and its link lands on /change-requests/2. REPOSITORIES row renders '<name> <description> 1 open change' with link /repositories/5 (name, description, open-change count, link). NOTIFICATIONS shows unread items ('firing passed', 'firing started') each rendered as a working link to its target (/builds/2). Sections render in order heading -> open change requests -> repositories -> notifications. No 'journey' in visible text; props carry no journey feed/prop — the only 'journey' string in the raw HTML is the nested journey_event descriptor inside each notification item, not a feed. No page errors.
```

### E8

met

#### Observations

```text
E4/E8 probe on GET / as a fresh signed-in user (real Chrome): h1 'dashboard' with subtitle; exactly one PRIMARY 'New repository' action (ember button-styled <a href=/repositories/new>) beside the heading — the only other 'New repository' link is a small non-primary inline link inside the empty state, which reads 'Three steps and your work lands on passing evidence: 1 Open a change request 2 Commit in the browser 3 Land on passing evidence'. No 'journey' anywhere in the visible page text; page props (Inertia data-page) have keys change_requests/repositories/notifications only, no journey prop/feed.
```

```text
E5/E6/E7/E8 probe on GET / as a signed-in user owning a repo with an OPEN change request whose fired build succeeded (real Chrome, full UI loop: create repo -> open CR -> worktree edit -> commit & fire checks -> build 'succeeded'): OPEN CHANGE REQUESTS row renders '#1 <title> <repo> · change/1 | open | succeeded' (title, repository, branch, state, latest check state) and its link lands on /change-requests/2. REPOSITORIES row renders '<name> <description> 1 open change' with link /repositories/5 (name, description, open-change count, link). NOTIFICATIONS shows unread items ('firing passed', 'firing started') each rendered as a working link to its target (/builds/2). Sections render in order heading -> open change requests -> repositories -> notifications. No 'journey' in visible text; props carry no journey feed/prop — the only 'journey' string in the raw HTML is the nested journey_event descriptor inside each notification item, not a feed. No page errors.
```
