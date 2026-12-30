# Acceptance brief: code\-browser

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
A person can open a repository in the browser and browse its code on any branch: the Code tab and deep-linked /code paths show the file tree, directory navigation with breadcrumbs, and a file viewer with line numbers, markdown and image previews, and binary or oversized files offered as a download, with view permission enforced and path-traversal paths refused.
```

```text
The oracle checks route responses only; it does not see the page as a person sees it in a real browser — rendered markdown and image previews, line numbers, tree and breadcrumb usability — nor how browsing behaves on repositories far larger than those exercised.
```

None.

None.

None.

#### E2

##### Promises

P2

```text
A person can browse branches and commit history with authors: a branch list marking the default branch and linking change-request branches to their change requests, recent commits on a ref with author and date, a commit page showing metadata and the diff against its parent, and a change-request page listing its commits from base to head.
```

```text
The oracle checks route responses and the branch/commit data behind them; it does not see the pages as a person scans them in a browser — following a change-request branch link to its change request, reading relative dates, or the commit page's diff as rendered.
```

None.

None.

None.

#### E3

##### Promises

P3

```text
Commits carry honest attribution: a commit made through the browser shows the signed-in user's name and email, a commit made from a kiln agent step shows the documented kiln-agent identity, and the history views show the authors.
```

```text
The oracle verifies the author fields recorded on commits; it does not see the author name and email actually displayed in the history and commit pages a person reads in the browser.
```

None.

None.

None.

#### E4

##### Promises

P4

```text
Diffs render correctly for renames, quoted paths, binary files, hunk headers, and root or merge commits without a parent.
```

```text
The oracle checks the diff content returned for a commit; it does not see the diff as rendered on the commit and change-request pages in a browser — hunk alignment, rename presentation, the binary-file notice — or diff shapes beyond those exercised.
```

None.

None.

None.

#### E5

##### Promises

P5

```text
From the user's point of view this is P1: the Code tab and /code deep links on any branch show the file tree, breadcrumbs, and file viewer with previews and safe downloads, within view permission and without path traversal.
```

```text
The oracle behind this promise drives the code-browsing routes and checks responses; it does not see the browsing experience as rendered in a real browser (previews, line numbers, tree navigation feel) or on repositories far larger than those exercised.
```

None.

None.

None.

#### E6

##### Promises

P6

```text
From the user's point of view this is P2: a person sees the branch list with the default marked and change-request links, recent commits on a ref, a commit page with its diff against its parent, and the change-request page listing its commits from base to head.
```

```text
The oracle behind this promise checks the branch, commit and change-request pages' responses; it does not see those pages as a person follows them in a real browser — branch-to-change-request navigation, date readability, the commit diff as rendered.
```

None.

None.

None.

#### E7

##### Promises

P7

```text
From the user's point of view this is P3: a browser-made commit is authored by the signed-in user and an agent-made commit by the documented kiln-agent identity, and the history views the person reads show those authors.
```

```text
The oracle behind this promise verifies the author identity stored on commits; it does not see the author shown in the rendered history and commit views, nor attribution on commits created outside the exercised paths.
```

None.

None.

None.

#### E8

##### Promises

P8

```text
From the user's point of view this is P4: diffs the person opens render correctly for renames, quoted paths, binary files, hunk headers, and root or merge commits without a parent.
```

```text
The oracle behind this promise checks the diff data served for a commit; it does not see the diff as rendered on the commit and change-request pages in a browser, or diff shapes beyond those exercised.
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
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```

### E2

met

#### Observations

```text
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```

### E3

met

#### Observations

```text
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```

```text
Public reads (nwdes examine read of the workspace public projection): docs/feature/code-browser/acceptance.md fixes rows E1-E8, where E5-E8 restate P1-P4 from the user's point of view; docs/feature/code-browser/brief.md records the request (tacoda/kiln#7) requiring Code view with tree/breadcrumbs/line numbers/markdown+image preview/binary+size-guard download/deep links/missing-path refusal, RepositoryPolicy::view enforcement, path-traversal rejection, branch list with default marked and CR links, commit list with author name+email+date, commit page with parent diff, CR page listing base..head commits, browser commits authored as the signed-in user and kiln/agent steps as kiln-agent <agent@kiln.local>, and diff robustness for renames/quoted paths/hunk headers/root+merge commits; docs/feature/code-browser/architecture.md names the public oracles per slice (GET /repositories/:id?tab=code and /code/<path>?ref=<branch>; GET /commits/<branch>, /commit/<sha>, /change-requests/:id; POST /change-requests/:id/files/commit; git diff shapes); docs/review.md (public) records that validation refusals (duplicate email, weak email, missing fields) come back with precise messages and the input kept.
```

### E4

met

#### Observations

```text
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```

### E5

met

#### Observations

```text
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```

### E6

met

#### Observations

```text
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```

### E7

met

#### Observations

```text
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```

```text
Public reads (nwdes examine read of the workspace public projection): docs/feature/code-browser/acceptance.md fixes rows E1-E8, where E5-E8 restate P1-P4 from the user's point of view; docs/feature/code-browser/brief.md records the request (tacoda/kiln#7) requiring Code view with tree/breadcrumbs/line numbers/markdown+image preview/binary+size-guard download/deep links/missing-path refusal, RepositoryPolicy::view enforcement, path-traversal rejection, branch list with default marked and CR links, commit list with author name+email+date, commit page with parent diff, CR page listing base..head commits, browser commits authored as the signed-in user and kiln/agent steps as kiln-agent <agent@kiln.local>, and diff robustness for renames/quoted paths/hunk headers/root+merge commits; docs/feature/code-browser/architecture.md names the public oracles per slice (GET /repositories/:id?tab=code and /code/<path>?ref=<branch>; GET /commits/<branch>, /commit/<sha>, /change-requests/:id; POST /change-requests/:id/files/commit; git diff shapes); docs/review.md (public) records that validation refusals (duplicate email, weak email, missing fields) come back with precise messages and the input kept.
```

### E8

met

#### Observations

```text
Declared e2e suite (nwdes examine suite e2e = npm run test:e2e, CHROME_PATH=/usr/bin/google-chrome, BASE_URL=http://localhost:8000) run once from the lane root against the served app (worker+Reverb up at localhost:8000): exit 0, kept output read from scratch/suite-output/e2e.{status,stdout,stderr}. Quoted stdout: '> test:e2e > node tests/e2e/core-loop.mjs' then steps 'register; create a repository; repository tabs are URL-backed and survive reload; browse the repository code in the browser; browse commits and a commit diff; open a change request; change request primary tabs are URL-backed; open the worktree; select README.md and edit it; save; commit and fire checks; wait for the firing; land the change request' and final line 'core loop passed: <forwarded>/repositories/11 - change request 10'; e2e.status = 'exit 0'. A person drove all of this in real Chrome against the served app.
```

```text
Probe 'kiln route:list' lists the registered web surface, including the code-browser routes: GET /repositories/{repository}/code -> code::root; GET /repositories/{repository}/code/{*path} -> code::show (deep-linkable path capture); GET /repositories/{repository}/commits/{*ref} -> commits::index; GET /repositories/{repository}/commit/{sha} -> commits::show; GET /repositories/{repository}/branches/{*branch} -> branches::show; GET /change-requests/{change_request} -> change_requests::show; POST /change-requests/{change_request}/files/commit -> change_request_files::commit (browser commit); plus GET /repositories/{repository} (the ?tab=code tab page) and git smart-HTTP /git/{repository}/{*path}.
```
