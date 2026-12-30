# Architecture brief: repo\-agent\-credentials

## Paradigm

object_oriented

## Shared records

None.

## Slices

### S1

#### Targets

src\/support\/agent\_config\.rs

Extend

None.

src\/services\/mcp\.rs

Extend

None.

src\/http\/handlers\/settings\.rs

Extend

None.

src\/workflows\/agent\_session\.rs

Extend

None.

resources\/js\/pages\/Settings\.tsx

Extend

None.

tests\/agents\.rs

Extend

None.

tests\/settings\.rs

Extend

None.

tests\/agents\.rs

#### Verification

```text
cargo test -- --test-threads=1 --test agents --test settings
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /settings/agents with an MCP server entry carrying auth; an agent tool call mcp__{server}__{tool} against a local mock HTTP server
```

```text
The mock server receives the bearer token and custom headers; the stored token is encrypted and never serialized to the browser; a 401 surfaces as a tool result without the token
```

```text
Headers are not sent, the plaintext token appears in props/logs/tool results, or old name-url config breaks
```

##### Promises

P6

#### Prefactoring

None.

#### Records

None.

### S2

#### Targets

database\/migrations\/2026\_12\_13\_000000\_add\_llm\_provider\_to\_repositories\_table\.rs

Create

None.

src\/models\/repository\.rs

Extend

None.

src\/services\/llm\.rs

Extend

None.

src\/workflows\/build\_pipeline\.rs

Extend

None.

src\/actions\/dispatch\_agent\.rs

Extend

None.

src\/workflows\/agent\_session\.rs

Extend

None.

src\/http\/handlers\/repository\_settings\.rs

Extend

None.

src\/http\/handlers\/repositories\.rs

Extend

None.

src\/routes\/web\.rs

Extend

None.

resources\/js\/pages\/Repositories\/Show\.tsx

Extend

None.

tests\/repository\_settings\.rs

Extend

None.

tests\/agents\.rs

Extend

None.

tests\/repository\_settings\.rs

#### Verification

```text
cargo test -- --test-threads=1 --test repository_settings --test agents
```

#### Supports

None.

None.

None.

#### Public oracle

```text
POST /repositories/{id}/settings/llm with provider/base_url/api_key/model by an admin; agent dispatch and kiln/agent workflow step on the repository
```

```text
The agent run uses the repository's base URL, model and key; without a repo key it falls back to the user credential; with.model changes only the model; the key never appears in page props
```

```text
A non-admin can change it, the key appears in props, or the run uses the user key while a repo key is set
```

##### Promises

P5

#### Prefactoring

None.

#### Records

None.

### S3

#### Targets

src\/workflows\/agent\_session\.rs

Extend

None.

src\/support\/agent\_config\.rs

Extend

None.

src\/http\/handlers\/settings\.rs

Extend

None.

tests\/settings\.rs

Extend

None.

tests\/agents\.rs

Extend

None.

tests\/settings\.rs

#### Verification

```text
cargo test -- --test-threads=1 --test settings --test agents --test repository_settings
```

#### Supports

None.

None.

None.

#### Public oracle

```text
GET /settings and GET /repositories/{id} with stored keys; an agent session whose provider call fails
```

```text
Page props and session errors contain no provider or MCP key material; masking is reused; name-url MCP lines parse as before
```

```text
Any key plaintext appears in props, the session result, or logs
```

##### Promises

P7

#### Prefactoring

None.

#### Records

None.

## ADRs

None.
