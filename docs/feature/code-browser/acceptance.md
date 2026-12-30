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

None.
