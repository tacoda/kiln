# Acceptance brief: interaction\-states

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
A refused action on an Inertia visit redirects back to the originating page with the reason in flash data and the submitted input preserved (no dedicated error page for page-fired refusals; direct navigation keeps the error page).
```

```text
The automated checks cannot see whether the text the user already typed is visibly restored in the form fields after the redirect back; only a person watching the page confirms that.
```

None.

None.

None.

#### E2

##### Promises

P2

```text
Destructive actions ask through the shared accessible ConfirmDialog naming the exact consequence; no bare confirm() remains.
```

```text
The automated checks cannot see screen-reader semantics beyond role/aria attributes; they assert the dialog role and label text only.
```

None.

None.

None.

#### E3

##### Promises

P3

```text
Submit buttons disable and show processing while in flight (no double submits); pages show loading states instead of blank; failed background refreshes keep the page and say so.
```

```text
The automated checks cannot see pixel-level loading rendering; they assert the processing indicator text and the failed-refresh message, not visuals.
```

None.

None.

None.

#### E4

##### Promises

P4

```text
The Files editor guards unsaved changes on file switch, tab navigation and page unload; the unsaved indicator clears on save; a failed content fetch shows an error with retry instead of a blank page.
```

```text
A browser-native unload prompt is not observable by the automated checks; only the in-app guards and the unsaved indicator are asserted.
```

None.

None.

None.

#### E5

##### Promises

P5

```text
Error pages render human-size messages with a contextual next-step link and never expose absolute paths or internals, including 500s in debug mode.
```

```text
The automated checks cannot see server-side log content; they only assert the error page never contains the absolute path.
```

None.

None.

None.

#### E6

##### Promises

P6

```text
Slice S1: a refused action on an Inertia visit redirects back to the originating page with the reason in flash data and the submitted input preserved.
```

```text
The automated checks cannot see whether the typed text is visibly restored in the fields after the redirect back; only a person watching the page confirms that.
```

None.

None.

None.

#### E7

##### Promises

P7

```text
Slice S2: destructive actions ask through the shared accessible dialog naming the exact consequence; no bare browser confirm remains.
```

```text
The automated checks cannot see screen-reader semantics beyond role/aria attributes.
```

None.

None.

None.

#### E8

##### Promises

P8

```text
Slice S3: submit buttons disable and show processing while in flight; failed background refreshes keep the page and say so.
```

```text
The automated checks cannot see pixel-level rendering; they assert indicator text and messages only.
```

None.

None.

None.

#### E9

##### Promises

P9

```text
Slice S4: the file editor guards unsaved changes on file switch, tab navigation and page unload; the indicator clears on save; a failed fetch offers retry.
```

```text
A browser-native unload prompt is not observable by the automated checks.
```

None.

None.

None.

#### E10

##### Promises

P10

```text
Slice S5: error pages render human-size messages with a contextual next-step link and never expose absolute paths or internals, including 500s in debug mode.
```

```text
The automated checks cannot see server-side log content.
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
O1 refusal path: src/app.rs:31-92 renders Refusal as 303 back with flash.error + with_input on non-GET Inertia requests, keeps 409/Error page otherwise; errors.respond sanitizes 5xx. tests/interaction_states.rs (6 tests, all green in the docker run, 157 passed 0 failed over 25 binaries) asserts exact flash messages for self-approval refusal, land of a decided CR, dispatch without provider, failed save; _old_input shared in handle_inertia_requests.rs:22 and restored via the old prop fallback; non-Inertia 409 and direct-navigation 404 covered.
```

### E2

met

#### Observations

```text
O2 confirmations: grep finds no bare confirm( left in resources/js; ConfirmForm/ConfirmDialog wrap every destructive action on ChangeRequests/Show.tsx, Files.tsx, Settings.tsx, Repositories/Show.tsx (close CR, delete file, retire environment, remove member, disable/delete mirror, remove skill/plugin, replace token, delete repository with typed-name witness); e2e steps in tests/e2e/core-loop.mjs assert the alertdialog opens on Close and Escape cancels.
```

### E3

met

#### Observations

```text
O3 loading/processing: aria-busy plus a processing label on the approve/land/rebase buttons (ChangeRequests/Show.tsx:239,264,289) and on Files.tsx action buttons; the console auto-refresh failure sets an alert instead of blanking the page; e2e asserts the processing indicator and the failed-refresh alert.
```

### E4

met

#### Observations

```text
O4 unsaved guard: Files.tsx:61 dirty state; beforeunload listener at :150-152; confirmSwitch (:69) blocks file switches while dirty; confirmLeave (:70) plus a router before-handler block tab/navigation while dirty; indicator clears only on save success; e2e asserts the dialog naming unsaved changes cancels both switch and tab navigation and the count reads 0 after save.
```

### E5

met

#### Observations

```text
O5 error pages: Error.tsx renders the message without uppercase and offers contextual next steps (back to where you were, dashboard); the 500 test posts an agent-skill source ending in .git that fails to clone and asserts the response shows Internal Server Error and never the absolute path, with APP_DEBUG=true in tests; direct-navigation 404 keeps the Error component.
```

### E6

met

#### Observations

```text
O1 refusal path: src/app.rs:31-92 renders Refusal as 303 back with flash.error + with_input on non-GET Inertia requests, keeps 409/Error page otherwise; errors.respond sanitizes 5xx. tests/interaction_states.rs (6 tests, all green in the docker run, 157 passed 0 failed over 25 binaries) asserts exact flash messages for self-approval refusal, land of a decided CR, dispatch without provider, failed save; _old_input shared in handle_inertia_requests.rs:22 and restored via the old prop fallback; non-Inertia 409 and direct-navigation 404 covered.
```

### E7

met

#### Observations

```text
O2 confirmations: grep finds no bare confirm( left in resources/js; ConfirmForm/ConfirmDialog wrap every destructive action on ChangeRequests/Show.tsx, Files.tsx, Settings.tsx, Repositories/Show.tsx (close CR, delete file, retire environment, remove member, disable/delete mirror, remove skill/plugin, replace token, delete repository with typed-name witness); e2e steps in tests/e2e/core-loop.mjs assert the alertdialog opens on Close and Escape cancels.
```

### E8

met

#### Observations

```text
O3 loading/processing: aria-busy plus a processing label on the approve/land/rebase buttons (ChangeRequests/Show.tsx:239,264,289) and on Files.tsx action buttons; the console auto-refresh failure sets an alert instead of blanking the page; e2e asserts the processing indicator and the failed-refresh alert.
```

### E9

met

#### Observations

```text
O4 unsaved guard: Files.tsx:61 dirty state; beforeunload listener at :150-152; confirmSwitch (:69) blocks file switches while dirty; confirmLeave (:70) plus a router before-handler block tab/navigation while dirty; indicator clears only on save success; e2e asserts the dialog naming unsaved changes cancels both switch and tab navigation and the count reads 0 after save.
```

### E10

met

#### Observations

```text
O5 error pages: Error.tsx renders the message without uppercase and offers contextual next steps (back to where you were, dashboard); the 500 test posts an agent-skill source ending in .git that fails to clone and asserts the response shows Internal Server Error and never the absolute path, with APP_DEBUG=true in tests; direct-navigation 404 keeps the Error component.
```
