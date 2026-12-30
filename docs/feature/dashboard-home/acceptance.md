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
Environment: scratch DB kiln_examine on kiln-pg (172.18.0.2:5432) migrated (30 migrations); reverb:start, queue:work and 'kiln serve --port 8000' running with APP_ENV=local APP_DEBUG=true APP_URL=http://127.0.0.1:8000 DATABASE_URL=.../kiln_examine CACHE_STORE=database QUEUE_CONNECTION=database SESSION_DRIVER=database BROADCAST_CONNECTION=reverb INERTIA_SSR=false MAIL_MAILER=log; GET /up returns 200, guests redirect / and /repositories/new to /login. Declared suite e2e run once via 'nwdes examine suite --workspace /tmp/nwdes-examine-s7xm30q2 e2e' with CHROME_PATH=/usr/bin/google-chrome and BASE_URL=http://127.0.0.1:8000 forwarded: exit 0; kept output scratch/suite-output/e2e.stdout shows the core loop passed end-to-end in a real Chrome: register, open /repositories/new from the command palette, create a repository from the new page without build commands, open a change request, open the worktree, edit README.md, save, commit and fire checks, wait for the firing, land the change request; final line '✓ core loop passed: <forwarded>/repositories/1 · change request 1'.
```

```text
GET /repositories/new as a signed-in user (real Chrome, BASE_URL=http://127.0.0.1:8000): headings 'new repository', 'Create', 'Import from an existing URL'; form fields are exactly name (text), description (optional), starter_ci checkbox with checked=true by default (label 'Add a starter CI workflow', help text 'Seeds .kiln/workflows/ci.toml with one editable job that fires on every push and change request. Uncheck to start with just the README.'), and import_url ('Public URL', placeholder https://github.com/owner/repo); submit buttons 'Create repository' and 'Import repository'; zero fields matching command/mirror and the page text never mentions 'commands' or 'mirror'.
```

```text
Create flow (real Chrome): POST /repositories with name=probe-alpha, description, starter_ci left at its default on -> 302 redirect landing on /repositories/2 (repo page h1 'probe-alpha'); the seeded first commit 'Initialize probe-alpha' on main contains README.md and .kiln/workflows/ci.toml, whose content is a clear editable starter job (name='CI', on=['push','change_request'], one [jobs.build] job with a single echo step and the comment 'Edit this file to run your real checks'). With the checkbox unchecked (probe-beta -> /repositories/3) the first commit contains README.md only, no ci.toml.
```

### E2

unmet

#### Observations

```text
Negative create cases as a signed-in user (real Chrome): (1) duplicate name probe-alpha -> POST /repositories returns 302 to /repositories/new, the re-rendered page has props.errors={} , no [role=alert]/error element, no aria-invalid, no error text in body innerText, and the name input is cleared; no new repositories row (count stayed 1) and no new storage/repos directory. (2) invalid name 'bad name!!' -> identical silent 302 with empty errors bag. (3) Via the JSON API (Accept: application/json) the same two failures return 422 with {'message':'The name has already been taken.'/'The name field format is invalid.','errors':{'name':[...]}} - so the message exists at the API layer but is never rendered inline on the form.
```

```text
Failed import (real Chrome): POST /repositories with name=probe-imp5 and import_url=https://invalid.invalid/x/y.git returns 409 and renders a message page: "409 THE IMPORT FROM HTTPS://INVALID.INVALID/X/Y.GIT FAILED - IS THE URL REACHABLE AND PUBLIC? (THE COMMAND git clone --bare <url> ./storage/repos/6.git FAILED WITH EXIT CODE 128 ...) The kiln refused this. Read the message, adjust, and fire again."; afterwards no repositories row like probe-imp% exists (count 0), the storage/repos directory count is unchanged, and the dashboard lists no trace of it. An import_url containing shell metacharacters (https://invalid.invalid/a;touch MARKER;#) is rejected by format validation with 422 "The import url field format is invalid." and executes nothing (marker file absent) - no command injection via import_url observed.
```

product_violation

#### Waiver

None.

### E3

met

#### Observations

```text
Create flow (real Chrome): POST /repositories with name=probe-alpha, description, starter_ci left at its default on -> 302 redirect landing on /repositories/2 (repo page h1 'probe-alpha'); the seeded first commit 'Initialize probe-alpha' on main contains README.md and .kiln/workflows/ci.toml, whose content is a clear editable starter job (name='CI', on=['push','change_request'], one [jobs.build] job with a single echo step and the comment 'Edit this file to run your real checks'). With the checkbox unchecked (probe-beta -> /repositories/3) the first commit contains README.md only, no ci.toml.
```

### E4

met

#### Observations

```text
Dashboard / for a fresh signed-in user with nothing yet (real Chrome): h1 'dashboard' with blurb 'Your repositories, open changes, and what the kiln is telling you.'; section headings in order: 'open change requests', 'repositories', 'notifications'; exactly two visible anchors labeled 'New repository', both href=/repositories/new - one primary-styled (filled bg-ember button in the page header) and one secondary small link inside the empty state (bg-kiln-surface text-xs), so exactly one primary 'New repository' action; the empty state text mentions opening a change request, committing, and passing evidence/checks (the three-step loop).
```

### E5

met

#### Observations

```text
Dashboard / for a signed-in user owning repo probe-fixture with open CR #2, two succeeded builds and unread notifications (real Chrome; CR branch change/1 was pushed via git smart HTTP and fired build 3 'succeeded'): sections render in order - heading, then 'open change requests' row '#1 Probe CR for dashboard | probe-fixture | change/1 | open | succeeded' as a link href=/change-requests/2 (GET /change-requests/2 renders the CR page, h1 '#1 Probe CR for dashboard open'); props change_requests[0] carries title, head_branch, base_branch, state, repository, link, latest_check={id:3,status:'succeeded'}; then 'repositories' row 'probe-fixture | fixture repo for dashboard sections | 1 open change' linking to /repositories/4 (props repositories[0] has name, description, link, open_change_count:1); then 'notifications' listing unread entries each as a link to its target ('firing passed - firing #3 passed' -> /builds/3, 'firing started - firing #3 started on change/1' -> /builds/3, etc.; props notifications[] each have journey_event summary and link).
```

### E6

met

#### Observations

```text
Dashboard / for a signed-in user owning repo probe-fixture with open CR #2, two succeeded builds and unread notifications (real Chrome; CR branch change/1 was pushed via git smart HTTP and fired build 3 'succeeded'): sections render in order - heading, then 'open change requests' row '#1 Probe CR for dashboard | probe-fixture | change/1 | open | succeeded' as a link href=/change-requests/2 (GET /change-requests/2 renders the CR page, h1 '#1 Probe CR for dashboard open'); props change_requests[0] carries title, head_branch, base_branch, state, repository, link, latest_check={id:3,status:'succeeded'}; then 'repositories' row 'probe-fixture | fixture repo for dashboard sections | 1 open change' linking to /repositories/4 (props repositories[0] has name, description, link, open_change_count:1); then 'notifications' listing unread entries each as a link to its target ('firing passed - firing #3 passed' -> /builds/3, 'firing started - firing #3 started on change/1' -> /builds/3, etc.; props notifications[] each have journey_event summary and link).
```

### E7

met

#### Observations

```text
Dashboard / for a signed-in user owning repo probe-fixture with open CR #2, two succeeded builds and unread notifications (real Chrome; CR branch change/1 was pushed via git smart HTTP and fired build 3 'succeeded'): sections render in order - heading, then 'open change requests' row '#1 Probe CR for dashboard | probe-fixture | change/1 | open | succeeded' as a link href=/change-requests/2 (GET /change-requests/2 renders the CR page, h1 '#1 Probe CR for dashboard open'); props change_requests[0] carries title, head_branch, base_branch, state, repository, link, latest_check={id:3,status:'succeeded'}; then 'repositories' row 'probe-fixture | fixture repo for dashboard sections | 1 open change' linking to /repositories/4 (props repositories[0] has name, description, link, open_change_count:1); then 'notifications' listing unread entries each as a link to its target ('firing passed - firing #3 passed' -> /builds/3, 'firing started - firing #3 started on change/1' -> /builds/3, etc.; props notifications[] each have journey_event summary and link).
```

### E8

met

#### Observations

```text
Journey-feed absence on dashboard / (real Chrome, full page HTML including the embedded Inertia data-page JSON): zero occurrences of 'journey' in the whole HTML; dashboard props keys are exactly errors, name, auth, features, palette, head, change_requests, repositories, notifications - no journey or feed prop; no journey feed is rendered; the only 'journey' wording found anywhere is prose on the /notifications page ('every entry comes from the journey'), not on the dashboard. Also observed: right after the e2e suite ran, storage/repos contained 2.git while the repositories table had only row id 1; after my own create of repository id 2 that directory was reused, so dirs and rows are consistent again (1.git-4.git <-> rows 1-4).
```
