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

None.
