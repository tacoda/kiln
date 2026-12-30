# Architecture brief: interaction\-states

## Paradigm

procedural

## Shared records

None.

## Slices

### S1

#### Targets

src\/app\.rs

Extend

None.

src\/http\/middleware\/handle\_inertia\_requests\.rs

Extend

None.

resources\/js\/layouts\/app\_layout\.tsx

Extend

None.

resources\/js\/components\/form\_field\.tsx

Extend

None.

tests\/interaction\_states\.rs

Extend

None.

tests\/interaction\_states\.rs

#### Verification

```text
cargo test --test interaction_states -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST an action that is refused (approve own change, land a decided request, dispatch without a provider, save without a worktree) with X-Inertia
```

```text
303 back to the originating page; the page's flash.error names the reason; the flashed input is restored
```

```text
The refusal renders a full-page 409 error or the input is lost
```

##### Promises

P6

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

resources\/js\/components\/confirm\_form\.tsx

Create

None.

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

None.

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Extend

None.

resources\/js\/pages\/Settings\.tsx

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/e2e\/core\-loop\.mjs

Extend

None.

tests\/e2e\/core\-loop\.mjs

#### Verification

```text
npm run test:e2e
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Click close change request, delete file, retire environment, disable mirror, remove member, delete skill/plugin, replace token, delete repository, cancel run
```

```text
An alertdialog opens; Escape cancels; confirming submits the action
```

```text
A destructive action runs without the dialog or a bare window.confirm remains
```

##### Promises

P7

#### Prefactoring

None.

#### Records

None.

### S3

#### Targets

resources\/js\/pages\/ChangeRequests\/Show\.tsx

Extend

None.

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Extend

None.

tests\/e2e\/core\-loop\.mjs

#### Verification

```text
npm run test:e2e
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Submit any form; trigger the console refresh failure path
```

```text
The submit button is disabled and shows processing; no double submit; the page is never blank
```

```text
A submit can fire twice or a page blanks on a failed refresh
```

##### Promises

P8

#### Prefactoring

None.

#### Records

None.

### S4

#### Targets

resources\/js\/pages\/ChangeRequests\/Files\.tsx

Extend

None.

tests\/e2e\/core\-loop\.mjs

Extend

None.

tests\/e2e\/core\-loop\.mjs

#### Verification

```text
npm run test:e2e
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Edit a file, then click another file or a tab; reload the page; fail a content fetch
```

```text
A confirm dialog asks before discarding; beforeunload warns; the unsaved indicator clears after save; the fetch error shows a retry
```

```text
Dirty edits are silently discarded or a failed fetch blanks the editor
```

##### Promises

P9

#### Prefactoring

None.

#### Records

None.

### S5

#### Targets

src\/app\.rs

Extend

None.

resources\/js\/pages\/Error\.tsx

Extend

None.

tests\/interaction\_states\.rs

Extend

None.

tests\/interaction\_states\.rs

#### Verification

```text
cargo test --test interaction_states -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
Directly navigate to a missing page; trigger a 500 whose logged detail contains a temporary absolute path
```

```text
The 404 keeps the dedicated Error page; the 500 page shows the bare reason and never the path
```

```text
A 500 response body contains the absolute path or the message is uppercased
```

##### Promises

P10

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
