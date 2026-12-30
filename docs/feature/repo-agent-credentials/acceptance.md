# Acceptance brief: repo\-agent\-credentials

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
As a repository admin I can configure a repository-level LLM provider (provider, base URL, model, encrypted API key) in repository settings; workflow agent steps and dispatched agents use it first, the user credential is the fallback, and with.model overrides only the model. The key is never shown in the page.
```

```text
The automated oracle does not see the human feel of the settings page: whether the stored-values summary (set/unset, base URL, model) reads clearly to an admin.
```

yes

None.

None.

#### E2

##### Promises

P2

```text
As an admin or user I can run test-connection on the repository provider and on my own provider in Settings; it makes one small safe request and reports success or failure inline without storing anything extra.
```

```text
The automated examination cannot judge that the inline success/failure report is understandable to a non-expert; it only checks that a clear result is shown and nothing secret is exposed.
```

yes

None.

None.

#### E3

##### Promises

P3

```text
As a user I can attach a bearer token and/or custom headers to each MCP server in Settings, stored encrypted and never displayed; agent calls send those headers, and auth errors come back as a tool result that does not leak the token.
```

```text
The automated examination verifies headers on the wire and non-leakage in reports, not a real third-party MCP service's acceptance of the credentials.
```

yes

None.

None.

#### E4

##### Promises

P4

```text
Provider and MCP secrets never appear where a user can see them or in what the agent reports back, and a pre-existing plain name-url MCP config keeps working unchanged.
```

```text
The automated examination sees only what the exercised user flows show and report back; it cannot audit what the server retains in its own archives outside those flows.
```

yes

None.

None.

#### E5

##### Promises

P5

```text
P1 is satisfied (alias row).
```

```text
Alias of P1: same lacuna as the P1 row.
```

yes

None.

None.

#### E6

##### Promises

P6

```text
P3 is satisfied (alias row).
```

```text
Alias of P3: same lacuna as the P3 row.
```

yes

None.

None.

#### E7

##### Promises

P7

```text
P4 is satisfied (alias row).
```

```text
Alias of P4: same lacuna as the P4 row.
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

not_examined

#### Observations

```text
Declared suite e2e (npm run test:e2e via nwdes examine suite, kept output in workspace scratch/suite-output/e2e.stdout) ran against the served candidate at BASE_URL with Chrome: the responsive-shell spec passed every step, including visiting /settings and the repository page at 390px and asserting the shell invariants (top bar, one main landmark, skip link, no fixed margin, no horizontal scroll) on the changed pages; the core-loop spec passed register, repository creation, tabs, code browser, change request, and the refused-dispatch step showed the inline 'no LLM provider connected' alert while staying on the change request page.
```

```text
unobservable through the declared examination surface: the e2e suite (the project's own user-level command) does not drive the settings or repository-settings forms, and probes admit only the kiln binary; no declared input shows a user configuring a repository provider, running test-connection, attaching MCP auth, or seeing redaction in props
```

#### Waiver

None.

### E2

not_examined

#### Observations

```text
Declared suite e2e (npm run test:e2e via nwdes examine suite, kept output in workspace scratch/suite-output/e2e.stdout) ran against the served candidate at BASE_URL with Chrome: the responsive-shell spec passed every step, including visiting /settings and the repository page at 390px and asserting the shell invariants (top bar, one main landmark, skip link, no fixed margin, no horizontal scroll) on the changed pages; the core-loop spec passed register, repository creation, tabs, code browser, change request, and the refused-dispatch step showed the inline 'no LLM provider connected' alert while staying on the change request page.
```

```text
unobservable through the declared examination surface: the e2e suite (the project's own user-level command) does not drive the settings or repository-settings forms, and probes admit only the kiln binary; no declared input shows a user configuring a repository provider, running test-connection, attaching MCP auth, or seeing redaction in props
```

#### Waiver

None.

### E3

not_examined

#### Observations

```text
Declared suite e2e (npm run test:e2e via nwdes examine suite, kept output in workspace scratch/suite-output/e2e.stdout) ran against the served candidate at BASE_URL with Chrome: the responsive-shell spec passed every step, including visiting /settings and the repository page at 390px and asserting the shell invariants (top bar, one main landmark, skip link, no fixed margin, no horizontal scroll) on the changed pages; the core-loop spec passed register, repository creation, tabs, code browser, change request, and the refused-dispatch step showed the inline 'no LLM provider connected' alert while staying on the change request page.
```

```text
unobservable through the declared examination surface: the e2e suite (the project's own user-level command) does not drive the settings or repository-settings forms, and probes admit only the kiln binary; no declared input shows a user configuring a repository provider, running test-connection, attaching MCP auth, or seeing redaction in props
```

#### Waiver

None.

### E4

not_examined

#### Observations

```text
Declared suite e2e (npm run test:e2e via nwdes examine suite, kept output in workspace scratch/suite-output/e2e.stdout) ran against the served candidate at BASE_URL with Chrome: the responsive-shell spec passed every step, including visiting /settings and the repository page at 390px and asserting the shell invariants (top bar, one main landmark, skip link, no fixed margin, no horizontal scroll) on the changed pages; the core-loop spec passed register, repository creation, tabs, code browser, change request, and the refused-dispatch step showed the inline 'no LLM provider connected' alert while staying on the change request page.
```

```text
unobservable through the declared examination surface: the e2e suite (the project's own user-level command) does not drive the settings or repository-settings forms, and probes admit only the kiln binary; no declared input shows a user configuring a repository provider, running test-connection, attaching MCP auth, or seeing redaction in props
```

#### Waiver

None.

### E5

not_examined

#### Observations

```text
Declared suite e2e (npm run test:e2e via nwdes examine suite, kept output in workspace scratch/suite-output/e2e.stdout) ran against the served candidate at BASE_URL with Chrome: the responsive-shell spec passed every step, including visiting /settings and the repository page at 390px and asserting the shell invariants (top bar, one main landmark, skip link, no fixed margin, no horizontal scroll) on the changed pages; the core-loop spec passed register, repository creation, tabs, code browser, change request, and the refused-dispatch step showed the inline 'no LLM provider connected' alert while staying on the change request page.
```

```text
unobservable through the declared examination surface: the e2e suite (the project's own user-level command) does not drive the settings or repository-settings forms, and probes admit only the kiln binary; no declared input shows a user configuring a repository provider, running test-connection, attaching MCP auth, or seeing redaction in props
```

#### Waiver

None.

### E6

not_examined

#### Observations

```text
Declared suite e2e (npm run test:e2e via nwdes examine suite, kept output in workspace scratch/suite-output/e2e.stdout) ran against the served candidate at BASE_URL with Chrome: the responsive-shell spec passed every step, including visiting /settings and the repository page at 390px and asserting the shell invariants (top bar, one main landmark, skip link, no fixed margin, no horizontal scroll) on the changed pages; the core-loop spec passed register, repository creation, tabs, code browser, change request, and the refused-dispatch step showed the inline 'no LLM provider connected' alert while staying on the change request page.
```

```text
unobservable through the declared examination surface: the e2e suite (the project's own user-level command) does not drive the settings or repository-settings forms, and probes admit only the kiln binary; no declared input shows a user configuring a repository provider, running test-connection, attaching MCP auth, or seeing redaction in props
```

#### Waiver

None.

### E7

not_examined

#### Observations

```text
Declared suite e2e (npm run test:e2e via nwdes examine suite, kept output in workspace scratch/suite-output/e2e.stdout) ran against the served candidate at BASE_URL with Chrome: the responsive-shell spec passed every step, including visiting /settings and the repository page at 390px and asserting the shell invariants (top bar, one main landmark, skip link, no fixed margin, no horizontal scroll) on the changed pages; the core-loop spec passed register, repository creation, tabs, code browser, change request, and the refused-dispatch step showed the inline 'no LLM provider connected' alert while staying on the change request page.
```

```text
unobservable through the declared examination surface: the e2e suite (the project's own user-level command) does not drive the settings or repository-settings forms, and probes admit only the kiln binary; no declared input shows a user configuring a repository provider, running test-connection, attaching MCP auth, or seeing redaction in props
```

#### Waiver

None.
