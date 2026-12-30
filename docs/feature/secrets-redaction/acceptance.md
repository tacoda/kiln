# Acceptance brief: secrets\-redaction

## Slices

None.

## Expectations

### Rows

#### E1

##### Promises

P1

```text
Only a repository admin can manage environments and their secrets. A regular member with write access who tries to create, change, or delete an environment or a secret gets a clear refusal (HTTP 403), and the management controls are not offered in the UI to anyone without admin rights.
```

```text
The oracle observes the server-enforced refusal and the data the page is built from; it does not render the browser page itself, so hidden controls are judged from the exposed page data, not from rendered pixels.
```

yes

no

None.

#### E2

##### Promises

P2

```text
Per-key secret management is safe and write-only: adding, setting or rotating, or deleting one key never wipes the other keys; an empty submit is a no-op; key names must match the environment-variable format and cannot be duplicated; and secret values are never sent back to the browser. Older encrypted secret rows keep working.
```

```text
The oracle drives the per-key endpoints and inspects stored rows and responses; it does not see the encryption keys or key management, only that pre-existing encrypted rows remain readable and intact.
```

yes

no

None.

#### E3

##### Promises

P3

```text
Secret values stay masked in every stored and displayed surface — workflow step output and streams, console runs, agent session lines, search excerpts, stored error and refusal messages, and journey/notification summaries — including provider keys, git tokens, and mirror tokens, with short or empty values handled safely. A known secret echoed through each surface must be absent from database rows and HTTP responses.
```

```text
The oracle echoes a known secret through each named surface and asserts its absence in stored rows and returned responses; it cannot inspect server memory or internal transport between services, only persisted and returned data.
```

yes

no

None.

#### E4

##### Promises

P4

```text
Environment and key changes are audited: creating an environment, adding, rotating, or deleting a key, and retiring an environment each record a history event with names and counts only, plus the actor and the time — never secret values — and these events are visible in the repository history.
```

```text
The oracle reads the recorded history events and their fields; it does not observe the originating UI action itself, only the persisted event.
```

yes

no

None.

#### E5

##### Promises

P5

```text
Job and environment delivery is preserved: any job can still be given an environment and receive its values when it runs, a deploy job that uses an environment still waits for a person's approval before it runs, and secret values are passed only to child jobs, as before.
```

```text
The oracle runs jobs and observes delivered values and the approval gate from the outside; it does not inspect queue or scheduler internals.
```

yes

no

None.

### Waivers

None.

## Charter

None.

## Examination

None.
