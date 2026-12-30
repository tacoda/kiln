# Acceptance brief: history

## Slices

### S1

##### Covers

P1

```text
GET /repositories/{id}/history as the owner, a read member, a stranger, and a guest
```

```text
owner and read member get 200 with the events newest-first; stranger gets 403; guest redirects to login; rows carry kind, summary, actor-or-null, timestamp and target links
```

```text
tests/history.rs: the_history_page_renders_events_with_labels_actors_and_target_links and the_history_matches_repository_view_permissions
```

##### Disposition

Tested

tests\/history\.rs

the\_history\_page\_renders\_events\_with\_labels\_actors\_and\_target\_links

None.

###### Obligations

None.

##### Covers

P3

```text
GET /repositories/{id}/history?page=2 and with ?kind=admin / ?kind=runs / ?actor=system / ?actor=<id> / ?kind=deploys
```

```text
50 rows per page newest-first, page 2 holds the remaining rows, kind/actor filters apply, page links keep the query string, empty filter result renders an empty page
```

```text
tests/history.rs: the_history_paginates_newest_first_50_per_page and the_history_filters_by_kind_group_and_actor_via_the_url
```

##### Disposition

Tested

tests\/history\.rs

the\_history\_paginates\_newest\_first\_50\_per\_page

None.

###### Obligations

None.

##### Covers

P1

```text
GET /repositories/{id}/history as guest, stranger, read member, owner
```

```text
guest redirected, stranger 403, member and owner 200 — history visibility equals repository view
```

```text
tests/history.rs: the_history_matches_repository_view_permissions
```

##### Disposition

Tested

tests\/history\.rs

the\_history\_matches\_repository\_view\_permissions

None.

###### Obligations


##### Covers

P1

```text
GET /repositories/{id}/history after opening a change request, filing an issue, commenting, and a run
```

```text
the page props carry each event's kind, summary, actor, timestamp and /change-requests|/builds|/issues links matching the handler's serialization
```

```text
tests/history.rs: the_history_page_renders_events_with_labels_actors_and_target_links
```

##### Disposition

Tested

tests\/history\.rs

the\_history\_page\_renders\_events\_with\_labels\_actors\_and\_target\_links

None.

###### Obligations


### S2

##### Covers

P2

```text
POST /repositories, /members (add then re-role), /members/delete, /environments (with a planted secret), DELETE /environments, /mirrors, DELETE /mirrors, /issues, /issues/{id}/comments
```

```text
each action appends its promised event kind; environment events name the environment and variable count; no secret value appears in any summary or on the history page; issue events carry the issue link
```

```text
tests/history.rs: creating_a_repository_records_history, member_actions_record_history, environment_changes_record_history_without_secret_values, mirror_changes_record_history_without_the_token, issue_actions_record_history_linked_to_the_issue
```

##### Disposition

Tested

tests\/history\.rs

environment\_changes\_record\_history\_without\_secret\_values

None.

###### Obligations

None.

##### Covers

P2

```text
the same action set as above
```

```text
the events land on the repository's journey log and render on /history, the handler-consumer contract holds
```

```text
tests/history.rs: issue_actions_record_history_linked_to_the_issue asserts the /issues link renders
```

##### Disposition

Tested

tests\/history\.rs

issue\_actions\_record\_history\_linked\_to\_the\_issue

None.

###### Obligations


## Expectations

### Rows

#### E1

##### Promises

P1

```text
Opening /repositories/{id}/history as someone who can view the repository shows its event log newest-first, 50 per page, each row with kind, summary, actor (or system), timestamp, and links to the change request / run / issue / agent session it concerns
```

```text
The oracle sees the page's HTTP props (kind, summary, actor, links); the human label text itself renders client-side through the shared label map, which the oracle does not execute
```

None.

None.

None.

#### E2

##### Promises

P1

```text
A guest is redirected to login and a non-member gets 403 on the history page; one repository's events never appear in another's history
```

```text
The oracle covers owner, read member, and stranger; it does not enumerate every membership role combination
```

None.

None.

None.

#### E3

##### Promises

P3

```text
Kind-group and actor filters and the page number are URL query parameters: the page reflects them, page links keep them, and an empty result renders an empty state
```

```text
The empty-state copy and the clear-filter control render client-side; the oracle sees the empty data page and the filter props
```

None.

None.

None.

#### E4

##### Promises

P2

```text
Each significant action — creating the repository, adding, re-roling or removing a member, adding or disabling a mirror, saving or removing an environment, opening or commenting on an issue, approving a deploy — shows up in the repository's history, and a secret value never appears in it
```

```text
The oracle plants one known secret value and asserts its absence; it cannot prove no other secret encoding leaks
```

None.

None.

None.

#### E5

##### Promises

P3

```text
Filtering the history by kind group or actor and moving between pages all happen through the URL: the address bar carries the state, the rows match the filter, and an empty result shows an empty state
```

```text
The empty-state copy and the clear-filter control render client-side; the oracle sees the empty data page and the filter props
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
O3: browser probe against the running lane build: repository tab bar reads Changes, Issues, Runs, Workflows, Deploys, Members, Branches, Mirror, History; deep link GET /repositories/10/history renders event row 'repository created' / 'HistProbe created the repository' / actor HistProbe / timestamp, plus filter chips all+Changes+Runs+Issues+Agents+Reviews+Deploys+Admin and an actor select with 'every actor', 'system', and the user. No page errors.
```

### E2

met

#### Observations

```text
O5: permissions observed live: a guest hitting /repositories/10/history is redirected to /login; a second registered account gets HTTP 403 with copy 'THIS ACTION IS UNAUTHORIZED. You are not allowed to do that in this repository.' plus a 'back to the dashboard' affordance.
```

### E3

met

#### Observations

```text
O4: URL state observed live: /repositories/10/history?kind=admin keeps the 'repository created' row; ?kind=runs removes it and renders the empty state 'Nothing matches this filter - clear it to see the whole history.' with a clear-filter control; the address bar carries the filter. ?kind=bogus is rejected by query validation (redirect); ?actor=bogus returns HTTP 400.
```

### E4

met

#### Observations

```text
O3: browser probe against the running lane build: repository tab bar reads Changes, Issues, Runs, Workflows, Deploys, Members, Branches, Mirror, History; deep link GET /repositories/10/history renders event row 'repository created' / 'HistProbe created the repository' / actor HistProbe / timestamp, plus filter chips all+Changes+Runs+Issues+Agents+Reviews+Deploys+Admin and an actor select with 'every actor', 'system', and the user. No page errors.
```

```text
O6: public projection read (README.md, docs/feature/history/brief|acceptance|architecture.md): acceptance record lists every slice row (page render, pagination 50/page newest-first, kind/actor URL filters + empty result, guest/stranger/member/owner permissions, repository.created, member events, environment events without secret values, mirror events without token, issue events with links) with disposition Tested; architecture states the single label/group map on the model and RepositoryPolicy::view authorization.
```

### E5

met

#### Observations

```text
O4: URL state observed live: /repositories/10/history?kind=admin keeps the 'repository created' row; ?kind=runs removes it and renders the empty state 'Nothing matches this filter - clear it to see the whole history.' with a clear-filter control; the address bar carries the filter. ?kind=bogus is rejected by query validation (redirect); ?actor=bogus returns HTTP 400.
```
