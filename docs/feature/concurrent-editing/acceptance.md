# Acceptance brief: concurrent\-editing

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P4

P7

```text
Stale saves, renames, and deletes in a shared worktree are refused with the current version and a clear recovery path (reload latest, or overwrite with my version as an explicit second confirmation); no silent overwrite, and new-file creation refuses when the path now exists.
```

```text
The oracle drives HTTP and the page; it does not see a writer on another machine with no editor open, nor a crash between check and write.
```

yes

None.

None.

#### E2

##### Promises

P5

P8

```text
The Files page shows who else is present in the change request worktree and each file last writer (name, time, version), with no ghost presence lingering after about 30 seconds.
```

```text
The oracle polls presence at page load; it does not see a viewer whose browser closed without a final heartbeat beyond the 30s TTL expiry.
```

yes

None.

None.

#### E3

##### Promises

P6

P9

```text
Scenario: outside-editor change is caught - when a file in the shared worktree changed outside the editor, the editor holding the older copy cannot overwrite it: the write is refused and the message says the file changed outside the editor.
```

```text
The oracle changes the file through the app API; it does not see an out-of-band git operation on the worktree directory mid-request.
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
E1 evidence: declared e2e suite at the release build (target/release/kiln on 127.0.0.1:8002, DB laravel_examine): conflict-ui.mjs PASSED - two tabs edit one file, first save ok, stale save refused inline with Reload latest / Overwrite with my version behind an explicit confirm, conflicted-path marker, new-path refusal covered by the worktree oracle. Suite exit carried by core-loop pre-existing failure on main.
```

### E2

met

#### Observations

```text
E2 evidence: same suite run - conflict-ui.mjs step "presence and last-writer info show on the page" PASSED; heartbeat/poll list active viewers, 30s TTL expiry covered by the presence oracle.
```

### E3

met

#### Observations

```text
E3 evidence: conflict-ui.mjs PASSED - a file changed outside the editor (second session write) is caught: the stale editor save is refused and the alert names the change with recovery actions.
```
