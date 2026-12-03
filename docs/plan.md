# kiln plan

Where kiln goes next, in order. Each requirement lists its work items and how
we'll know it's done. Scope decision already made: no OAuth; accounts live in
the app.

## R1. Accounts in the app (drop OAuth)

Email and password sign-up and sign-in, no external identity provider.

- Make `users.password` required again; drop the `provider` / `provider_id`
  columns and the social-login routes, handler, and `.env` keys.
- Registration page and handler (`Valid<T>` with `Password` field, bcrypt
  rounds from config).
- Login page and handler using `Auth::attempt`, with
  `rate_limit::check` / `hit` / `clear` throttling failed attempts
  (5 per minute per email + IP).
- Login page marked `#[laravel::auth::page(login)]` so `Authenticate` keeps
  redirecting guests correctly.
- Tests: register, log in, log out, wrong password throttled, guests
  redirected.

Done when: a new user can sign up with email and password and land on the
dashboard, and no GitHub OAuth code remains.

## R2. Every repository gets mirrored

Mirroring stops being an add-on. Creating a repository includes choosing the
target forge (GitHub, GitLab, Bitbucket, or Gitea), and kiln keeps the remote
in sync.

- Move the forge/remote/token fields onto the repository creation flow (token
  stays encrypted, `Encrypted<String>`; may also be left empty for push-optional
  repos).
- Sync triggers: after every successful push (extend `AfterPush`), on the
  15-minute scheduler, and manually from the repository page.
- The sync workflow keeps its retry ladder (1m, 10m, 1h, 6h) so an outage on
  the far end is caught up automatically.
- Keep a "mirror disabled" toggle for repos that shouldn't leave the machine.
- Tests: creating a repo with a mirror starts a sync; push triggers a sync;
  a failed push retries.

Done when: creating a repo with a forge target produces a synced remote
without any extra setup.

## R3. Bitbucket and Gitea forge targets

The `Forge` enum gains `Bitbucket` and `Gitea`, with the right URL schemes and
status reporting for each.

| Forge | Push URL | Status API |
| --- | --- | --- |
| GitHub | `https://x-access-token:{token}@github.com/{repo}.git` | `POST /repos/{repo}/statuses/{sha}` |
| GitLab | `https://oauth2:{token}@gitlab.com/{repo}.git` | `POST /api/v4/projects/{id}/statuses/{sha}` (needs the numeric project ID) |
| Bitbucket | `https://x-token-auth:{token}@bitbucket.org/{repo}.git` | `POST /2.0/repositories/{repo}/commit/{sha}/statuses/build` |
| Gitea | `https://{token}@{host}/{repo}.git` (or basic auth) | `POST /api/v1/repos/{repo}/statuses/{sha}` |

- Extend `Forge` and the mirror form (per-forge remote placeholder and help
  text).
- Replace the GitHub-only `actions::build_status` with a per-forge reporter;
  the build workflow calls it the same way it does today.
- GitLab's API wants a numeric project ID; either store it alongside the
  remote or resolve it once via the API when the mirror is saved.
- Tests: a per-forge unit test for the URL builder, and one `client::fake`
  test per forge hitting the right status endpoint.

Done when: each of the four forges accepts a push from kiln and receives the
build's commit status.

## R4. Token-authenticated git endpoints (unlocks safe self-hosting)

In-app accounts make per-user access tokens natural, which closes the biggest
honest gap: git endpoints currently run without authentication.

- `POST /api/tokens` (or a settings page) mints a random token; store its hash
  (not the token) alongside the user, per the encryption guide's lookup rule.
- Git routes extract the token from HTTP basic auth, pass `REMOTE_USER` and
  `REMOTE_ADDR` into the `git http-backend` environment, and reject
  unauthenticated requests with `401` plus `WWW-Authenticate: Basic` so git
  prompts for credentials.
- Read (clone/fetch) stays open or token-gated as a repository setting; write
  (push) always requires a token held by a user with the `write` role.
- Tests: push without a token gets `401`; push with a viewer's token gets
  `403`; push with a writer's token lands.

Done when: a fresh clone-push cycle prompts for a token and enforces roles.

## Order and sequencing

1. R1 first: it removes the OAuth dependency and everything after it keys off
   real in-app users.
2. R2 and R3 together: mirroring-by-default needs the extra forges to make
   sense as a default choice.
3. R4 last: it's the security hardening pass that R1's tokens enable.

Each requirement ships as its own slice behind a green test suite; CI runs
the same checks locally (`cargo fmt`, `clippy -D warnings`, serial tests,
frontend checks).
