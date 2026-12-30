# Acceptance brief: sample\-repo

## Slices

### S1

##### Covers

P1

```text
A fresh signed-in user clicks Try a sample repository once
```

```text
A 303 redirect to the new run page; exactly one sample repository owned by the user, its default branch seeded to exactly a README, a small text file and the sample workflow file; one manual run on that workflow; after the queue advances, the run and all three of its job steps are Succeeded through real shell commands
```

```text
One click lands the user on the live run page of a passing run in a uniquely named seeded sample repository, with no terminal, LLM provider or manual setup
```

##### Disposition

Tested

tests\/sample\_repository\.rs

one\_click\_seeds\_a\_sample\_repository\_and\_lands\_on\_its\_passing\_run

```text
The seeded README and text file could drift byte-wise from the action's constants while the tree set, the parsed workflow structure and the passing run stay intact
```

###### Obligations




##### Covers

P1

```text
The same signed-in user clicks Try a sample repository a second time
```

```text
The click redirects to the existing latest run of the same single sample repository; no second repository row and no second run appear
```

```text
Clicking again creates no duplicate repository and no duplicate run
```

##### Disposition

Tested

tests\/sample\_repository\.rs

a\_second\_click\_reuses\_the\_sample\_repository\_and\_its\_latest\_run

None.

###### Obligations


##### Covers

P1

```text
One signed-in user clicks Try a sample repository twice at the same moment
```

```text
Both clicks redirect and exactly one sample repository row exists for the user
```

```text
Double-clicks or two tabs cannot create duplicate sample repositories
```

##### Disposition

Tested

tests\/sample\_repository\.rs

two\_concurrent\_clicks\_leave\_a\_single\_sample\_repository

None.

###### Obligations


##### Covers

P1

```text
A signed-in user clicks Try a sample repository while the seeding push fails
```

```text
A 409 refusal; the user's repository count is unchanged and no repository directory is left on disk
```

```text
A seeding failure removes the half-made sample and reports the error inline
```

##### Disposition

Tested

tests\/sample\_repository\.rs

a\_failed\_sample\_repository\_seed\_is\_refused\_and\_leaves\_nothing\_behind

```text
The refusal message's exact wording is not pinned; only the status and the cleanup are asserted
```

###### Obligations

None.

##### Covers

P1

```text
A signed-in user clicks Try a sample repository while the first candidate name is already taken by someone else
```

```text
The created sample repository takes the next free candidate name
```

```text
Every sample gets a unique, valid name even when the first candidate is taken
```

##### Disposition

Tested

tests\/sample\_repository\.rs

a\_taken\_name\_moves\_the\_sample\_repository\_to\_the\_next\_candidate

None.

###### Obligations


##### Covers

P1

```text
A signed-in user clicks Try a sample repository while the first two candidate names are already taken
```

```text
The created sample repository takes the third candidate name
```

```text
The sample name walks forward over taken candidates in order
```

##### Disposition

Tested

tests\/sample\_repository\.rs

two\_taken\_names\_move\_the\_sample\_repository\_two\_candidates\_forward

None.

###### Obligations


##### Covers

P1

```text
A signed-in user clicks Try a sample repository while only the second candidate name is taken, leaving a gap
```

```text
The created sample repository takes the first candidate name, which is still free
```

```text
A gap in taken names does not skip the first free candidate
```

##### Disposition

Tested

tests\/sample\_repository\.rs

a\_gap\_in\_taken\_names\_leaves\_the\_sample\_repository\_first\_candidate\_free

None.

###### Obligations


##### Covers

P1

```text
A signed-in user clicks Try a sample repository while only an unrelated repository name is taken
```

```text
The created sample repository still takes the first candidate name
```

```text
Unrelated names never consume a sample candidate
```

##### Disposition

Tested

tests\/sample\_repository\.rs

an\_unrelated\_name\_does\_not\_move\_the\_sample\_repository\_candidate

None.

###### Obligations


##### Covers

P1

```text
A signed-in user clicks Try a sample repository again after their sample repository was archived
```

```text
A 409 refusal; the sample repository row remains and no new run starts
```

```text
An archived sample is reused as-is and refuses a new run instead of being duplicated or deleted
```

##### Disposition

Tested

tests\/sample\_repository\.rs

an\_archived\_sample\_repository\_refuses\_a\_new\_run\_and\_stays

None.

###### Obligations

None.

##### Covers

P1

```text
A fresh account registers in the browser and clicks Try a sample repository once, then clicks again
```

```text
The first click lands on a run page that shows the run succeeded; the second click lands on the same run
```

```text
A new account watches a passing sample run from one click, with no terminal, LLM provider or manual setup
```

##### Disposition

Tested

tests\/e2e\/sample\-repo\.mjs

sample journey\: register\, one click\, watch the passing run\, click again lands on the same run

None.

###### Obligations

None.

##### Covers

P1

```text
A signed-out visitor uses the sample action
```

```text
A redirect to the login page, and the repositories table still holds zero rows afterwards
```

```text
Only a signed-in user can start a sample; a guest's click creates nothing
```

##### Disposition

Tested

tests\/sample\_repository\.rs

guests\_cannot\_start\_a\_sample\_repository\_and\_are\_sent\_to\_login

None.

###### Obligations

None.

### S2

##### Covers

P2

```text
A fresh signed-in user with no repositories opens the dashboard and opens the command palette
```

```text
The palette lists a Try a sample repository entry that POSTs /sample-repository instead of navigating to a page
```

```text
The command palette offers the one-click sample from any page, so a first-run user finds it without reading the dashboard
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_command\_palette\_offers\_the\_sample\_action\_on\_the\_dashboard

None.

###### Obligations

None.

##### Covers

P2

```text
A fresh signed-in user with no repositories opens the dashboard
```

```text
The first-run empty state shows the change-request loop explanation and a Try a sample repository action that POSTs /sample-repository, and carries no checklist while no sample repository exists
```

```text
The dashboard first-run empty state guides to a clear next action instead of a dead end
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_dashboard\_empty\_state\_offers\_the\_sample\_action\_and\_no\_checklist\_before\_a\_sample

None.

###### Obligations

None.

##### Covers

P2

```text
A signed-in user who already has a sample repository opens the dashboard
```

```text
The payload names the sample repository with its id, name and link so the guided checklist renders there
```

```text
After the sample, the dashboard shows the guided next-steps checklist
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_dashboard\_carries\_the\_sample\_repository\_for\_the\_checklist\_once\_one\_exists

None.

###### Obligations


##### Covers

P2

```text
A signed-in user opens the page of their sample repository
```

```text
The page is marked as a sample and offers the Try a sample repository action in its empty states, and the command palette offers it too
```

```text
The repository page explains the change-request loop and offers the sample action in its runs, workflows and change-request empty states
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_repository\_page\_marks\_a\_sample\_repository\_and\_offers\_the\_sample\_action

None.

###### Obligations


##### Covers

P2

```text
A signed-in user opens the page of an ordinary repository
```

```text
The page is not marked as a sample, so no checklist ever renders for it
```

```text
Non-sample repositories never show the guided checklist
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_repository\_page\_never\_marks\_an\_ordinary\_repository\_as\_a\_sample

```text
This row also passes if the page omits the sample props for every repository; the sample-marked rows in the same oracle catch that omission
```

###### Obligations


##### Covers

P2

```text
A signed-in user opens the change-request page of their sample repository while it has no change requests
```

```text
The empty state offers the next action, open a change request, plus the Try a sample repository action, and marks the repository as a sample
```

```text
The change-request page guides a first-run user to the next action instead of rendering a bare list
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_change\_request\_page\_empty\_state\_offers\_the\_sample\_action\_and\_marks\_a\_sample\_repository

None.

###### Obligations

None.

##### Covers

P2

```text
A signed-in user opens the run page of a run on their sample repository after opening a change request on it
```

```text
The run is marked as a sample and the payload carries the repository and the change request, so the checklist links to open a change request, edit and commit in the browser at /change-requests/{id}/files, and land on passing evidence at /change-requests/{id}
```

```text
After the sample, the run page shows the dismissible checklist with each step linked to the right place
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_run\_page\_marks\_a\_sample\_run\_and\_carries\_the\_change\_request\_for\_the\_checklist\_links

None.

###### Obligations


##### Covers

P2

```text
A signed-in user opens the run page of a run on an ordinary repository
```

```text
The run is not marked as a sample and carries no checklist context, so no checklist renders
```

```text
Non-sample runs never show the guided checklist
```

##### Disposition

Tested

tests\/sample\_onboarding\.rs

the\_run\_page\_never\_marks\_an\_ordinary\_repository\_run

```text
This row also passes if the run page omits the sample props for every run; the sample-run row in the same oracle catches that omission
```

###### Obligations


##### Covers

P2

```text
A fresh account registers in the browser, triggers the sample from the command palette, and follows the checklist on the resulting run page
```

```text
The empty states show the sample action and a next action; the palette entry POSTs and lands on the run page; the checklist links each step to open a change request, edit and commit in the browser, and land on passing evidence; dismissing the checklist persists across reloads through localStorage and never blocks rendering; an ordinary repository never shows the checklist
```

```text
A new account follows the guided onboarding from one click through the change-request loop, and the checklist dismissal sticks across pages
```

##### Disposition

Tested

tests\/e2e\/sample\-onboarding\.mjs

onboarding journey\: empty states\, palette sample action\, checklist links and dismissal

None.

###### Obligations


##### Covers

P1

```text
The same signed-in user clicks Try a sample repository a second time
```

```text
The click redirects to the existing latest run of the same single sample repository; no second repository row and no second run appear
```

```text
Clicking again creates no duplicate repository and no duplicate run
```

##### Disposition

Tested

tests\/sample\_repository\.rs

a\_second\_click\_reuses\_the\_sample\_repository\_and\_its\_latest\_run

None.

###### Obligations


##### Covers

P1

```text
One signed-in user clicks Try a sample repository twice at the same moment
```

```text
Both clicks redirect and exactly one sample repository row exists for the user
```

```text
Double-clicks or two tabs cannot create duplicate sample repositories
```

##### Disposition

Tested

tests\/sample\_repository\.rs

two\_concurrent\_clicks\_leave\_a\_single\_sample\_repository

None.

###### Obligations


##### Covers

P1

```text
A fresh signed-in user clicks Try a sample repository once
```

```text
The seeded default branch holds exactly the README, the small text file and the sample workflow file, and the workflow parses with the manual trigger, two root jobs forming a parallel pair, and one job needing both roots
```

```text
One click seeds a clean, quick, shell-only sample that the real pipeline can parse and run
```

##### Disposition

Tested

tests\/sample\_repository\.rs

one\_click\_seeds\_a\_sample\_repository\_and\_lands\_on\_its\_passing\_run

None.

###### Obligations



##### Covers

P1

```text
A signed-in user clicks Try a sample repository while earlier candidate names are already taken, including gaps and unrelated names
```

```text
The sample takes the first free candidate name in order, never a taken one
```

```text
Every sample gets a unique, valid name even when earlier candidates are taken
```

##### Disposition

Tested

tests\/sample\_repository\.rs

a\_taken\_name\_moves\_the\_sample\_repository\_to\_the\_next\_candidate

None.

###### Obligations


## Expectations

### Rows

#### E1

##### Promises

P1

```text
A signed-in user who clicks "Try a sample repository" once lands directly on the live run page of a passing run — no terminal, no LLM provider, no manual setup.
```

```text
Not yet evidenced: a single click from a signed-in session reaches the live run page of a passing run without terminal, LLM provider, or manual setup.
```

yes

None.

None.

#### E2

##### Promises

P1

```text
The sample repository is uniquely named and seeded so that its run passes.
```

```text
Not yet evidenced: unique repository naming plus seeding that produces a passing run.
```

yes

None.

None.

#### E3

##### Promises

P1

```text
Clicking "Try a sample repository" a second time creates no duplicate sample repository and no duplicate run.
```

```text
Not yet evidenced: a second click is idempotent — no duplicate repository or run.
```

yes

None.

None.

#### E4

##### Promises

P1

```text
When seeding fails, the partial sample artifacts are cleaned up and the failure is reported inline on the page.
```

```text
Not yet evidenced: seeding failure cleans up partial artifacts and reports inline.
```

yes

None.

None.

#### E5

##### Promises

P2

```text
On first run, the empty states of the Dashboard, repository, and change-request pages each show a clear next action and a short explanation of the change-request loop.
```

```text
Not yet evidenced: all three first-run empty states show a clear next action plus a short change-request-loop explanation.
```

yes

None.

None.

#### E6

##### Promises

P2

```text
After the sample run, a dismissible guided checklist links each next step — open a change request, edit and commit in the browser, land on passing evidence — to the right place.
```

```text
Not yet evidenced: a dismissible guided checklist after the sample links each next step to the right place.
```

yes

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
Feature e2e driver tests/e2e/sample-repo.mjs (run with BASE_URL/CHROME_PATH against the booted lane app) passed: fresh registered account POSTs /sample-repository, the 303 is followed to a run page /builds/3, the page shows a 'succeeded' status, and a second POST lands on the same /builds/3 URL (no duplicate).
```

```text
Custom HTTP+browser probe of POST /sample-repository: response 303 with Location .../builds/7; in the scratch DB build 7 is status=succeeded, trigger=manual, workflow_path=.kiln/workflows/hello.toml, all 3 build_steps succeeded, wall time ~0.03s, and the user has llm_provider=null (no LLM provider, no terminal, no manual setup). A fresh page load of /builds/7 renders a visible 'succeeded' span. A second POST returns 303 to the same /builds/7; the dashboard still lists exactly 1 repository, the repository page lists exactly 1 run, and the repositories row count in the DB is unchanged.
```

### E2

met

#### Observations

```text
Custom HTTP+browser probe of POST /sample-repository: response 303 with Location .../builds/7; in the scratch DB build 7 is status=succeeded, trigger=manual, workflow_path=.kiln/workflows/hello.toml, all 3 build_steps succeeded, wall time ~0.03s, and the user has llm_provider=null (no LLM provider, no terminal, no manual setup). A fresh page load of /builds/7 renders a visible 'succeeded' span. A second POST returns 303 to the same /builds/7; the dashboard still lists exactly 1 repository, the repository page lists exactly 1 run, and the repositories row count in the DB is unchanged.
```

```text
Sample naming and seeding: two fresh users received differently named sample repositories (sample-5 and sample-6); git ls-tree of the sample repository's default branch shows exactly .kiln/workflows/hello.toml, README.md, notes/hello.txt under a single 'Seed the sample repository' commit; the manual build on hello.toml succeeded.
```

### E3

met

#### Observations

```text
Feature e2e driver tests/e2e/sample-repo.mjs (run with BASE_URL/CHROME_PATH against the booted lane app) passed: fresh registered account POSTs /sample-repository, the 303 is followed to a run page /builds/3, the page shows a 'succeeded' status, and a second POST lands on the same /builds/3 URL (no duplicate).
```

```text
Custom HTTP+browser probe of POST /sample-repository: response 303 with Location .../builds/7; in the scratch DB build 7 is status=succeeded, trigger=manual, workflow_path=.kiln/workflows/hello.toml, all 3 build_steps succeeded, wall time ~0.03s, and the user has llm_provider=null (no LLM provider, no terminal, no manual setup). A fresh page load of /builds/7 renders a visible 'succeeded' span. A second POST returns 303 to the same /builds/7; the dashboard still lists exactly 1 repository, the repository page lists exactly 1 run, and the repositories row count in the DB is unchanged.
```

### E4

met

#### Observations

```text
Seeding-failure probe (git failure faked by occupying the next repository git path with a plain file): POST /sample-repository answers 409 and the rendered error page states inline what failed - '409 - the sample repository was created but its setup failed: the command git init --bare --initial-branch=main ./storage/repos/6000.git failed with exit code 128 ... fatal: cannot mkdir ./storage/repos/6000.git: file exists' - with links back to the dashboard; the repositories row count is unchanged, no repository directory or storage/init temp dir is left behind, and after removing the obstacle the very same click succeeds (303 to /builds/13).
```

### E5

met

#### Observations

```text
Feature e2e driver tests/e2e/sample-onboarding.mjs passed end-to-end in a real browser: first-run dashboard empty state shows the loop explanation ('Three steps and your work lands on passing evidence:') plus a 'Try a sample repository' button; the Cmd+K command palette offers the sample action which POSTs and lands on /builds/{id}; the run page shows a dismiss button and 'open a change request' linking to /repositories/{id}/change-requests; the change-request page empty state offers 'Open change request' and the sample action; after opening a change request the run page links to /change-requests/{id}/files (edit in browser) and /change-requests/{id} (land/evidence); an ordinary repository never shows the checklist; dismissing the checklist persists across reloads and across to the dashboard (localStorage) and never blocks rendering.
```

```text
First-run repository page probe: a fresh user's ordinary (non-sample) repository page shows a clear next action and an explanation of the change-request loop, and carries no guided-checklist dismiss button; combined with the onboarding driver, the dashboard, repository, and change-request pages each show a next action plus loop explanation on first run.
```

### E6

met

#### Observations

```text
Feature e2e driver tests/e2e/sample-onboarding.mjs passed end-to-end in a real browser: first-run dashboard empty state shows the loop explanation ('Three steps and your work lands on passing evidence:') plus a 'Try a sample repository' button; the Cmd+K command palette offers the sample action which POSTs and lands on /builds/{id}; the run page shows a dismiss button and 'open a change request' linking to /repositories/{id}/change-requests; the change-request page empty state offers 'Open change request' and the sample action; after opening a change request the run page links to /change-requests/{id}/files (edit in browser) and /change-requests/{id} (land/evidence); an ordinary repository never shows the checklist; dismissing the checklist persists across reloads and across to the dashboard (localStorage) and never blocks rendering.
```

```text
Guided-checklist probe on a fresh sample run (/builds/10, succeeded in ~0.028s with 3/3 steps succeeded): the run page renders a dismiss button, 'open a change request' text and a link to /repositories/{id}/change-requests; after opening a change request in the browser the same run page links to /change-requests/{id}/files and /change-requests/{id}; clicking dismiss and reloading leaves zero dismiss buttons (localStorage persistence) while the page still renders; the dashboard and the repository page also show the checklist after the sample.
```
