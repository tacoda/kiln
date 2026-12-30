# Product brief: concurrent\-editing

## Request

```text
## Outcome

Two people — or a person and an agent — editing the same worktree cannot silently clobber each other's saved files; the UI warns when content changed and gives a clear choice instead of losing work.

## Why now

Worktree files are shared per change request; `save` and `rename` overwrite whatever is on disk with no base version check, no presence indicator and no "last edited by". Review T-11 and plan Phase 2 (T-11) call this out; for a team forge this is a data-loss bug.

## Requirements

- **Optimistic save**: file content responses include a content version (hash of current bytes plus maybe mtime); save/rename/delete include the version the editor loaded. On mismatch, refuse the write (400/409 refusal shown inline on the Files page) with a message that the file changed since it was opened, the current version, and actions: "Reload latest" (discard local changes) or "Overwrite with my version" (explicit second confirmation, sends current version). No silent write.
- **Conflict UX**: dirty state remains intact after refusal; highlight the file in the tree; inline alert; accessible. Rename/delete also refuse on stale version. New file creation refuses if path now exists.
- **Presence / last edit**: while the Files page is open, show who else is viewing/editing that change request's worktree (heartbeat endpoint or presence channel with expiry; no flaky ghost users after ~30s). Track per-file last writer (name, time, version) for saves/commits/agent changes where identifiable; show "last edited by X at T" and warn before opening a file changed within the session? At minimum: presence list + last-writer metadata + stale-save guard.
- **Agent interactions**: if an agent or console/command changes files, the next save from a stale editor is caught by version mismatch; show a clear message naming that the file changed outside the editor.
- Avoid new flaky state: heartbeat failure/expiry must be graceful; tests use explicit clocks/advance or injectable expiry.
- Tests: concurrent save scenario (two clients/versions) second refused and can reload or overwrite; stale delete/rename refused; last-writer metadata; presence expiry; no false refusals on normal save.

## Acceptance criteria

- [ ] Stale saves/renames/deletes are refused with a clear recovery path; no silent overwrite.
- [ ] Presence and last-edit information are shown without ghost state.
- [ ] Tests and E2E pass.

## Out of scope

Locking/checkout, CRDT/merging, real-time collaborative editing, mobile editing.

## Dependencies

Uses components/refusals from `#2`/`#6`.
```

## Work

L

```text
Shared worktrees never silently clobber saves: stale writes are refused with a recovery path, presence and last-edit info are visible, and no ghost state appears
```

### Rework

None.

## Promises

### P4

Outcome

```text
Stale saves, renames, and deletes in a shared worktree are refused with the current version and a clear recovery path (reload latest, or overwrite with my version as an explicit second confirmation); no silent overwrite, and new-file creation refuses when the path now exists
```

#### Amendment

None.

### P5

Outcome

```text
The Files page shows who else is present in the change request's worktree and each file's last writer (name, time, version), with no ghost presence lingering after about 30 seconds
```

#### Amendment

None.

### P6

Scenario

```text
Outside-editor change is caught
```

```text
a worktree file changed outside the editor (by an agent, the console, or another person)
```

```text
the stale editor saves, renames, or deletes it
```

```text
the write is refused and the message names that the file changed outside the editor
```

#### Amendment

None.

### P7

Outcome

```text
P4
```

#### Amendment

None.

### P8

Outcome

```text
P5
```

#### Amendment

None.

### P9

Outcome

```text
P6
```

#### Amendment

None.

## Scope

None.

## Decisions

None.

## Journey

None.

## Slices

### S4

```text
Stale worktree writes are refused via content-version check
```

#### Promises

P7

#### Depends on

None.

#### Slice work

None.

### S5

```text
Presence and last-writer information are visible without ghosts
```

#### Promises

P8

#### Depends on

None.

#### Slice work

None.

### S6

```text
The Files page shows conflict and presence inline with a recovery path
```

#### Promises

P9

#### Depends on

None.

#### Slice work

None.
