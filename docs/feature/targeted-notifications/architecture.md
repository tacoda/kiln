# Architecture brief: targeted\-notifications

## Paradigm

object_oriented

## Shared records

None.

## Slices

### S1

#### Targets

src\/actions\/notify\.rs

Create

None.

src\/actions\/record\_journey\.rs

Extend

None.

tests\/notifications\.rs

#### Verification

```text
cargo test --test notifications -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
record a journey event
```

```text
only the resolved participants hold a notification row
```

```text
an unrelated member holds a row
```

##### Promises

P5

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

src\/models\/journey\_event\.rs

Extend

None.

src\/http\/handlers\/notifications\.rs

Extend

None.

src\/http\/handlers\/dashboard\.rs

Extend

None.

src\/mail\/notification\_mail\.rs

Extend

None.

tests\/notifications\.rs

#### Verification

```text
cargo test --test notifications -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
open the notifications list
```

```text
every item carries the link to its target, or the history fallback
```

```text
an item with a target carries no link
```

##### Promises

P6

#### Prefactoring

None.

#### Records

None.

### S3

#### Targets

src\/http\/handlers\/notifications\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

tests\/notifications\.rs

#### Verification

```text
cargo test --test notifications -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
open a notification
```

```text
that notification is read and the target opens; the list page itself marks nothing
```

```text
viewing the list marks all read
```

##### Promises

P6

#### Prefactoring

None.

#### Records

None.

### S4

#### Targets

database\/migrations\/2026\_12\_30\_000002\_add\_notification\_preferences\_to\_users\_table\.rs

Create

None.

src\/support\/notification\_preferences\.rs

Create

None.

src\/models\/user\.rs

Extend

None.

src\/http\/handlers\/settings\.rs

Extend

None.

tests\/notifications\.rs

#### Verification

```text
cargo test --test notifications -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
save preferences with a category off, then record an event of that category
```

```text
no notification row and no queued mail for the suppressed category
```

```text
a suppressed category still notifies
```

##### Promises

P7

#### Prefactoring

None.

#### Records

None.

### S5

#### Targets

src\/actions\/notify\.rs

Extend

None.

src\/actions\/record\_journey\.rs

Extend

None.

resources\/views\/mail\/notification\-mail\.html

Extend

None.

README\.md

Extend

None.

\.env\.example

Extend

None.

tests\/notifications\.rs

#### Verification

```text
cargo test --test notifications -- --test-threads=1
```

#### Supports

None.

None.

None.

#### Public oracle

```text
record an event that notifies someone
```

```text
a NotificationMail job is queued with the absolute target URL; a mail failure leaves the action Ok
```

```text
mail is sent inline during the request
```

##### Promises

P8

#### Prefactoring

None.

#### Records

None.

### S6

#### Targets

resources\/js\/pages\/Notifications\/Index\.tsx

Extend

None.

resources\/js\/pages\/Dashboard\.tsx

Extend

None.

resources\/js\/pages\/Settings\.tsx

Extend

None.

tests\/notifications\.rs

#### Verification

```text
npm run check && npm run types:check
```

#### Supports

None.

None.

None.

#### Public oracle

```text
render the notifications page and settings
```

```text
links, unread styling, empty state, pagination and preference checkboxes render from the payload
```

```text
a notification row is not clickable to its target
```

##### Promises

P6

P7

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
