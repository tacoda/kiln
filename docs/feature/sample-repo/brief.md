# Product brief: sample\-repo

## Request

```text
## Outcome

A new account reaches a passing run and understands the core loop in under a minute — no terminal, no LLM provider, no manual setup.

## Why now

Registration currently lands on a long create form with no walkthrough or example; time-to-first-value depends on writing TOML and waiting for builds. Review PM finding 6, U-11 and R8's "stranger can follow a journey without instruction" call for a sample path.

## Requirements

- A one-click "Try a sample repository" action from the first-run Dashboard/repository empty state (and command palette):
  - Creates a uniquely named repository for the user seeded with: README explaining what to try, a small text file, and `.kiln/workflows/hello.toml` using only shell tools that exist in the runtime (e.g., `test`, `echo`) with quick jobs (one parallel pair, one `needs` dependency) that pass in seconds.
  - Starts a run of that workflow on the default branch (manual or push-equivalent) through the existing run pipeline so the user lands on a live run page; it must pass without network/package installs/LLM.
  - Idempotent and safe: clicking twice does not create duplicates; failure while seeding cleans up and reports inline.
- Guided next steps shown on the run/repo/Dashboard after the sample (dismissible or naturally clears): 1) open a change request, 2) edit a file and commit in the browser to fire checks, 3) land when evidence passes; each step links to the right place. Keep the checklist non-blocking and not persisted in a flaky way (localStorage or a simple user field is fine).
- Improve first-run empty states across Dashboard/repository/CR with a clear next action and short explanation of the change request loop; avoid dead ends and push-only instructions.
- Tests: one-click sample creates repo/commit/workflow and starts a run; run passes with real shell commands (fake queue/advance); duplicate click idempotency; cleanup on failure; E2E for the sample path if practical.

## Acceptance criteria

- [ ] A new user can click once and watch a passing run in a seeded repo.
- [ ] Sample data is clean, quick, shell-only, and clearly explained.
- [ ] Duplicate/failed creation handled; inline errors.
- [ ] Empty states guide the next action.
- [ ] Tests pass.

## Out of scope

Interactive tour libraries, sample agent/LLM runs, demo deployments.

## Dependencies

Recommended after `#3` (new repository page) and `#2`.
```

## Work

M

```text
A new account clicks once and watches a passing run in a seeded sample repository, then follows guided next steps through the change-request loop
```

### Rework

None.

## Promises

### P1

Outcome

```text
A signed-in user clicks "Try a sample repository" once and lands on a live run page of a passing run in a uniquely named, seeded sample repository — no terminal, no LLM provider, no manual setup; a second click creates no duplicate, and a seeding failure cleans up and reports inline.
```

#### Amendment

None.

### P2

Outcome

```text
First-run empty states across the Dashboard, repository, and change-request pages show a clear next action and a short explanation of the change-request loop, and after the sample a dismissible guided checklist links each next step (open a change request, edit and commit in the browser, land on passing evidence) to the right place.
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

### S1

```text
Clicking "Try a sample repository" creates a uniquely named repository seeded with a README, a small text file, and .kiln/workflows/hello.toml (shell-only jobs: one parallel pair, one needs dependency), commits them on the default branch, and starts a manual run through the existing pipeline that passes in seconds without network, installs, or LLM; clicking again reuses the same repository, and a seeding failure removes the repository and reports the error inline.
```

#### Promises

P1

#### Depends on

None.

#### Slice work

M

```text
One click to a passing sample run
```

##### Rework

None.

### S2

```text
The Dashboard/repository/change-request first-run empty states and the command palette offer the sample action and a clear next action explaining the change-request loop; after the sample, a dismissible guided checklist on the run, repository, and dashboard pages links to opening a change request, editing and committing in the browser, and landing on passing evidence.
```

#### Promises

P2

#### Depends on

None.

#### Slice work

S

```text
Guided first-run onboarding UI
```

##### Rework

None.
