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
A signed-out visitor uses the sample action
```

```text
A redirect to the login page and no repository created
```

```text
Only a signed-in user can start a sample
```

##### Disposition

Tested

tests\/sample\_repository\.rs

guests\_cannot\_start\_a\_sample\_repository\_and\_are\_sent\_to\_login

None.

###### Obligations

None.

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

None.
