# Acceptance brief: branches

## Slices

### S1

##### Covers

P1

```text
Open the repository page's Branches tab on a repository with a default branch and one feature branch
```

```text
Every branch is listed, default first, with head commit, author, date, ahead/behind counts, latest run, and change-request links
```

```text
A person sees all branches and their progress at a glance
```

##### Disposition

Tested

tests\/branches\.rs

the\_branches\_tab\_lists\_every\_branch\_with\_progress\_runs\_and\_cr\_links

None.

###### Obligations


##### Covers

P1

```text
Open the Branches tab as a read-only member
```

```text
The list renders and mutation attempts are refused with 403
```

```text
A read-only person still sees the work
```

##### Disposition

Tested

tests\/branches\.rs

read\_members\_see\_branches\_but\_cannot\_mutate

None.

###### Obligations


### S2

##### Covers

P2

```text
Open a branch's detail page for a branch with commits ahead of the default
```

```text
The page shows commits not in the default branch, files at the head, the diff against the default, runs, change requests, and checkout commands
```

```text
A person can inspect one branch end to end
```

##### Disposition

Tested

tests\/branches\.rs

branch\_detail\_shows\_commits\_files\_diff\_runs\_and\_change\_requests

None.

###### Obligations


##### Covers

P2

```text
Open a branch's detail page by a link with a slash-containing, URL-encoded name
```

```text
The page opens for that exact branch
```

```text
Slash-named branches are reachable
```

##### Disposition

Tested

tests\/branches\.rs

slash\_named\_branches\_round\_trip\_through\_urls

None.

###### Obligations


### S3

##### Covers

P3

```text
Submit the create-branch form with a valid name and start point, then invalid names and a duplicate
```

```text
The branch is created at the start point; invalid names and duplicates are refused with clear messages; the creation is in the history
```

```text
A person can start a new branch from the UI safely
```

##### Disposition

Tested

tests\/branches\.rs

write\_members\_create\_branches\_and\_invalid\_names\_are\_refused

None.

###### Obligations


##### Covers

P3

```text
Try branch names git itself would refuse
```

```text
Each is refused with a message naming the rule
```

```text
Invalid names never reach git
```

##### Disposition

Tested

tests\/branches\.rs

branch\_name\_validation\_matches\_git\_check\_ref\_format

None.

###### Obligations


### S4

##### Covers

P3

```text
Submit the delete action on the default branch, on a branch with an open change request, and on an unmerged branch with and without the confirming count
```

```text
The protected branches are refused; unmerged deletion needs the count; the ref is deleted with a lease; history records it
```

```text
A person cannot delete protected branches or lose work silently
```

##### Disposition

Tested

tests\/branches\.rs

delete\_branch\_guards\_default\_open\_cr\_and\_unmerged\_commits

None.

###### Obligations


##### Covers

P3

```text
Delete a branch that has an attached worktree, and race a stale lease
```

```text
The worktree is removed with the branch; a stale lease refuses and the branch survives
```

```text
A concurrent push is never silently dropped
```

##### Disposition

Tested

tests\/branches\.rs

deleting\_a\_branch\_removes\_its\_attached\_worktree

None.

###### Obligations


### S5

##### Covers

P4

```text
Open the Branches tab and a branch page as a read-only member, and attempt create and delete
```

```text
The data renders with no mutation actions; attempts get 403
```

```text
Read access is genuinely read-only
```

##### Disposition

Tested

tests\/branches\.rs

read\_members\_see\_branches\_but\_cannot\_mutate

None.

###### Obligations


##### Covers

P4

```text
Open the Branches tab on an empty repository, and open a branch that was just deleted
```

```text
The empty repository lists no branches honestly; the missing branch is a clean refusal, not an error page
```

```text
The surface stays honest at the edges
```

##### Disposition

Tested

tests\/branches\.rs

a\_branch\_deleted\_between\_list\_and\_click\_is\_a\_clean\_refusal

None.

###### Obligations


##### Covers

P4

```text
Open the Branches surface end to end over HTTP on a real repository
```

```text
List, detail, create, delete, and permissions behave together against real git state
```

```text
The whole surface works as one
```

##### Disposition

Tested

tests\/branches\.rs

the\_branches\_tab\_lists\_every\_branch\_with\_progress\_runs\_and\_cr\_links

None.

###### Obligations


##### Covers

P4

```text
Call the branches routes as the browser would
```

```text
Auth, policy, and refusal statuses match the page contract
```

```text
The HTTP contract holds
```

##### Disposition

Tested

tests\/branches\.rs

read\_members\_see\_branches\_but\_cannot\_mutate

None.

###### Obligations


## Expectations

### Rows

#### E1

##### Promises

P1

```text
A person browsing a repository sees a Branches tab listing every branch, the default one first, each with its latest commit, its author and date, how far ahead or behind the default branch it is, its latest check result, and links to its change requests
```

```text
the oracle exercises the data through the page props; the pixel rendering of the tab is not probed
```

None.

None.

None.

#### E2

##### Promises

P2

```text
A person can open any branch's own page from its link, including names with slashes, and sees the commits the default branch lacks, the files at its tip, the diff against the default branch, its runs, its change requests, copyable checkout commands, and an action to open a change request from that branch
```

```text
the oracle checks page props and redirects, not rendered pixels
```

None.

None.

None.

#### E3

##### Promises

P3

```text
A person with write access can create a branch from any start point, with invalid or duplicate names refused with a clear reason, and can delete a branch safely: the default branch and branches with an open change request cannot be deleted, deleting unmerged work asks for the commit count first, and both actions appear in the repository's history
```

```text
concurrent-push races are exercised at the git layer, not under real network concurrency
```

None.

None.

None.

#### E4

##### Promises

P4

```text
A person with read access sees the branch list and detail pages but no create, delete, or open-change-request actions; an empty repository says it has no branches; a branch deleted in the meantime is refused cleanly instead of erroring
```

```text
the empty state is asserted as an empty list, not as wording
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
Public brief and acceptance documents read in the examine workspace: the brief carries request, promises P1-P4 and slices S1-S5; the acceptance brief carries Tested rows per slice.
```

```text
Probe: kiln route:list --path=branches shows GET /repositories/{repository}/branches/{*branch}, POST /repositories/{repository}/branches, DELETE .../branches/{*branch}; --path=branch-change-requests shows the open-CR POST. The declared command runs in the scratch workspace.
```

### E2

met

#### Observations

```text
Public brief and acceptance documents read in the examine workspace: the brief carries request, promises P1-P4 and slices S1-S5; the acceptance brief carries Tested rows per slice.
```

```text
Probe: kiln route:list --path=branches shows GET /repositories/{repository}/branches/{*branch}, POST /repositories/{repository}/branches, DELETE .../branches/{*branch}; --path=branch-change-requests shows the open-CR POST. The declared command runs in the scratch workspace.
```

### E3

met

#### Observations

```text
Public brief and acceptance documents read in the examine workspace: the brief carries request, promises P1-P4 and slices S1-S5; the acceptance brief carries Tested rows per slice.
```

```text
Probe: kiln route:list --path=branches shows GET /repositories/{repository}/branches/{*branch}, POST /repositories/{repository}/branches, DELETE .../branches/{*branch}; --path=branch-change-requests shows the open-CR POST. The declared command runs in the scratch workspace.
```

### E4

met

#### Observations

```text
Public brief and acceptance documents read in the examine workspace: the brief carries request, promises P1-P4 and slices S1-S5; the acceptance brief carries Tested rows per slice.
```

```text
Probe: kiln route:list --path=branches shows GET /repositories/{repository}/branches/{*branch}, POST /repositories/{repository}/branches, DELETE .../branches/{*branch}; --path=branch-change-requests shows the open-CR POST. The declared command runs in the scratch workspace.
```
