# kiln review — solo developer, first-run hands-on (2026-12-11)

**Account:** solo-review-2fgzsn@kiln.test (fresh registration). **Repos:** solo-review-demo (#6), plus an import attempt. Screenshots in `/tmp/kiln-review/shots/solo/**`.

## One-paragraph verdict

Kiln's core thesis — "all development in the browser: open a change request, edit files in a worktree, press commit, checks fire, land on evidence" — is not currently usable by a solo developer. The browser editor cannot save a file (`dirty` is never set, so Save is permanently disabled) and the file tree renders no filenames, so the edit→commit→checks loop is dead before it starts. There is also no working way to create a repository with content: an empty repo has no initial commit (opening a change request crashes with a raw git error), and import always fails (the bare repo is created first, then `git clone --bare` into the same non-empty directory). A determined user can seed a repo by minting a git token and pushing over git's smart HTTP — which works — but that is the opposite of "nothing local is required." Live log streaming is broken (`POST /broadcasting/auth` returns 403 for every user). What does work is genuinely good: registration validation, the strict TOML workflow parser (a malformed workflow failed loudly with the file named), the evidence gate that keeps Land disabled until a firing passes, the console, and the previously-reported "bare Conflict" agent-dispatch error, which is now a helpful message. The product is a promising skeleton with a broken front door and a broken main loop.

## Top findings

### 1. Blocker — the browser editor cannot save or commit anything
- **Evidence:** `resources/js/pages/ChangeRequests/Files.tsx:224` sets `onChange={setContent}` but never sets `dirty`; the only `setDirty(false)` call is the file-click handler at `:164`. The Save button is gated `disabled={processing || !path || binary || !dirty}` (`:247`), and Commit is gated `disabled={... changed.length === 0 ...}` (`:280`). Because `dirty` is never `true`, Save is always disabled; because nothing can be saved, `changed` (from `worktree_status`) stays empty and Commit is always disabled. Observed in the browser: after typing into the editor, "Save to worktree [disabled]" and "Commit & fire checks [disabled] · Changed files: 0" (shot `13-editor-edited.png`).
- **User impact:** every solo user — the entire "edit in the browser, press commit, checks fire" loop is unusable.
- **Recommendation:** `onChange={(v) => { setContent(v); setDirty(true); }}` (and clear `dirty` on successful save). This is the single highest-leverage fix. 
- **Effort:** S.

### 2. Blocker — the file tree renders no filenames and clicking a file deselects it
- **Evidence:** `support/worktree_files` returns `Vec<(String, u64, bool)>` (serialized as `[[path,size,is_text],…]` — confirmed in the Inertia payload `"files":[[".kiln/workflows/ci.toml",110,true],["README.md",36,true]]`), but `Files.tsx:9` types it as `WorktreeFile = { path; size; is_text }` and reads `file.path` (`:159`, `:177`). Observed DOM: two `<button></button>` elements with empty text; clicking one runs `setPath(file.path)` → `setPath(undefined)`, which blanks the editor to "pick a file from the tree" (`:12`).
- **User impact:** every solo user — they cannot see which file is which, and cannot select a file to edit.
- **Recommendation:** serialize `worktree_files` as objects (or read `file[0]`); make the Rust/TS contract match. One-line mismatch, big blast radius.
- **Effort:** S.

### 3. Blocker — there is no working path to create a repository with content
- **Evidence (empty repo):** `support/git.rs:44` runs `git init --bare` with no seed commit; opening a change request calls `git branch change/1 HEAD` (`git.rs:96`) which fails with `fatal: not a valid object name: 'HEAD'`, surfaced as a raw 500 error dialog (observed). 
- **Evidence (import):** `src/http/handlers/repositories.rs:79` runs `create_repository` (`git init --bare`), then `:85` runs `git clone --bare <url> <same dir>`, which fails with "destination path already exists and is not an empty directory" → a 409 page (observed importing `https://github.com/octocat/Hello-World`).
- **User impact:** every solo user. The two advertised ways to start (create empty, import) are both broken. The only working path is to drop to the git CLI, mint a token on Settings, clone the empty repo, commit, and push — contradicting "nothing local is required" (plan.md decision #1).
- **Recommendation:** seed an initial commit (README + starter `.kiln/workflows/*.toml`) on repo creation, and make import clone into a temp dir then move, or skip the pre-`init`. 
- **Effort:** S/M.

### 4. High — live log streaming is broken (WebSocket auth 403)
- **Evidence:** `POST /broadcasting/auth` returns 403 for every authenticated user on both `http://127.0.0.1:8000` and `http://localhost:8000` (Playwright network capture). `Builds/Show.tsx` and `Files.tsx` both rely on `useEcho` for the streamed log tail and for the `.console.finished` / step-change reloads.
- **User impact:** everyone watching a firing or a console run — "logs stream live" (README) is false; pages do not update as steps complete, so a user sees "running" until they manually reload.
- **Recommendation:** fix the Reverb auth route/CSRF wiring so authenticated users get a 200 with a channel grant; verify with a private channel subscribe. 
- **Effort:** M.

### 5. High — a failed change-request creation leaves a zombie row with no branch or worktree
- **Evidence:** `src/actions/open_change_request.rs:18-41` commits the `ChangeRequest` row inside a transaction, then `create_change_branch` (`:42`) and `attach_worktree` (`:43`) run *after* the commit. When the branch cut fails (finding 3), the row persists. Observed: change request #1 "Add a README for the demo" exists at `/change-requests/4` with "No firings yet — push to change/1" — a branch that does not exist — and a disabled Land ("evidence: no firing yet").
- **User impact:** the solo user who hit finding 3 now has a phantom request that can never land, never fire, and cannot be deleted (finding 6).
- **Recommendation:** wrap branch/worktree creation in the same transaction or, better, delete the row on failure; and add a close/delete action.
- **Effort:** S.

### 6. Medium — change requests cannot be closed or deleted
- **Evidence:** `src/routes/web.rs` defines no DELETE/close route for change requests. Observed: no close/abandon affordance anywhere on the CR page.
- **User impact:** solo users who open a request by mistake, or hit a zombie, cannot recover; the list accumulates dead rows.
- **Recommendation:** a "close" action (delete branch + worktree, mark closed). 
- **Effort:** S.

### 7. Medium — two CI systems, and the create-repo form teaches the legacy one
- **Evidence:** the dashboard's New Repository form asks for "One build command per line" (a `commands` JSON column), while the actual modern path is `.kiln/workflows/*.toml` (`support/git.rs workflow_files`, `definition.rs`). `after_push.rs::start_pipeline` treats workflow files as primary and `commands` as fallback. The README's `laravel kiln:init` starter is never mentioned in the UI.
- **User impact:** a new solo user configures "commands" and never discovers workflow files, agents-as-steps, or approval gates — the differentiators.
- **Recommendation:** drop the commands field from the create form (or auto-write a starter workflow file), and surface `kiln:init` in-app. 
- **Effort:** M.

### 8. Medium — metaphor and mixed vocabulary confuse a first-time user
- **Evidence:** repo page reads "the chamber / the fire is cold · 0 loads / the coal bed / a cold kiln — no firings yet" (shot `08`); the empty checks message says "No firings yet — push to change/2" which directly contradicts the browser-first, no-push model; the dashboard still says "journey" though plan.md decision #3 says the UI should say "history"; the status badge concatenates onto the title ("#2 Solo: add a hello fileopen" in the aria, and the dashboard renders "…hello filesolo-review-demo · change/2" with no separator).
- **User impact:** a solo dev has to decode "loads" (firings) and "chamber" (repo) before they can act; the "push to change/2" hint sends them to the CLI.
- **Recommendation:** keep the kiln identity but put the GitHub-familiar word next to each metaphor term on first use, and fix the badge/title concatenation.
- **Effort:** S.

### 9. Medium — agent dispatch error page loses the user's place (prior finding #5 fixed, but incomplete)
- **Evidence:** dispatching with no provider now returns a helpful 409 — "no LLM provider connected: add one on the settings page or set ANTHROPIC_API_KEY" — with "back to the dashboard" and "settings" links (shot `15`). But it navigates to `/change-requests/5/agent-runs` and offers no "back to the change request" link.
- **User impact:** a solo user mid-review is ejected to an error page and must re-navigate to the request.
- **Recommendation:** render the refusal inline on the CR page (or add a "back to the request" link). 
- **Effort:** S.

### 10. Low — setup friction around LLM providers and notifications
- **Evidence:** `Settings.tsx` offers only Anthropic and OpenAI-compatible providers, with no "test connection" button (a key is only validated on first dispatch) and no guidance on obtaining a key. The README claims every notification "emails its recipient too," but there is no SMTP/email configuration surface anywhere in Settings or docs.
- **User impact:** a solo dev can't tell whether their agent is configured until it fails at dispatch; and the email claim is unverifiable/undocumented for a self-host.
- **Recommendation:** add a "test connection" action on the LLM form, and either document SMTP config or drop the email claim.
- **Effort:** S/M.

### 11. Low — hostname inconsistency (localhost vs 127.0.0.1)
- **Evidence:** the clone box renders `git clone http://localhost:8000/git/6` (from `APP_URL=http://localhost:8000` in `.env`), while the running instance and the review brief use `127.0.0.1`. `REVERB_HOST=localhost` also means WebSocket clients resolve differently from the page origin.
- **User impact:** minor confusion, but it compounds with the 403 streaming issue.
- **Recommendation:** derive the clone URL from the request host, not a hard-coded `APP_URL`.
- **Effort:** S.

## What works well

- **Registration** validates precisely (duplicate email, weak/short password) and lands on a clear empty-state dashboard that shows the create-repo form inline.
- **Git smart HTTP** is real: mint a token on Settings (shown once, stored as SHA-256), then clone/push to `/git/{id}` works with basic auth; a push fires `AfterPush` and creates a build.
- **The strict workflow parser is the best part.** A malformed `.kiln/workflows/ci.toml` I pushed failed the firing loudly with the file named (build #11), and the corrected file passed (build #12). Unknown keys/triggers are rejected (`definition.rs` `deny_unknown_fields`, `validate`).
- **The evidence gate holds:** Land stays disabled until a passing firing exists ("evidence: no firing yet"), exactly as the plan describes.
- **The console works:** `echo hello && ls -la` ran in the worktree, output stored on the record (`console_runs` #2, "succeeded"). (Only the live streaming of it is broken — finding 4.)
- **The Dec 4 "bare Conflict page" finding is fixed** — a no-provider dispatch now shows an actionable message.

## Missing features / simplifications not done

| Feature | Why it matters | Smallest viable version | Effort |
|---|---|---|---|
| Initial commit on repo creation | Without it, the very first change request cannot open | Write a seed README + starter workflow on create | S |
| Import into a fresh repo | Import is advertised and currently always fails | Clone to temp dir then rename, or skip pre-`init` | S |
| Close/delete a change request | Dead requests accumulate and can't be removed | A close action that deletes branch + worktree | S |
| File *tree* (vs flat list) | README says "file tree"; the sidebar is a flat DFS list, no directory grouping or navigation | Group files by directory, or a simple nested list | M |
| Inline errors on the CR page | Refusals (agent dispatch, rebase) eject the user to a full-page error | Render the refusal message near the action | S |
| LLM "test connection" | A solo user can't tell if their key works until dispatch fails | A one-shot ping using the stored key | S |
| Email/SMTP config for notifications | README claims email delivery; there's no config surface | Document env vars, or add a Settings section | S |
| Phone viewport pass | README claims "phone to production"; I did not have time to test 390×844 in this pass | Run the core loop at 390×844 and fix the obvious breakages | M |

## Code / feature smells

- **Dead state (`dirty`).** `Files.tsx` tracks `dirty` but never sets it true; the Save button is dead code as a result. Symptom of the editor never having been exercised end-to-end.
- **Rust tuple ↔ TS object mismatch** across the `worktree_files` boundary. The type lies in two directions at once; nothing enforces the Inertia prop shape.
- **Non-transactional side effects in `open_change_request`.** The CR row is committed, then branch/worktree creation runs outside the transaction, so failures leave orphans (finding 5).
- **Redundant repo initialization in the import path.** `create_repository` (`git init --bare`) runs unconditionally, then import clones into the same directory — the two steps fight each other.
- **Two CI sources of truth.** The `commands` JSON column coexists with `.kiln/workflows/*.toml`; the create form teaches the legacy one while the product runs the new one.
- **Stale vocabulary.** plan.md decision #3 ("the log is called history") is not reflected in the dashboard, which still says "journey".

## Questions / decisions for the owner

1. **Seed commit vs. require import/push?** Recommend: always seed a bare repo with a README and a starter workflow on create, so the first CR can open. Trade-off: the repo's first commit is kiln-generated rather than user-authored — acceptable for a starter.
2. **Keep or delete the legacy `commands` field?** Recommend: delete it from the UI and run only workflow files; migrate `commands` rows to a generated workflow once. Trade-off: a short migration, but removes the two-CI confusion permanently.
3. **Close/delete change requests — is "closed" a terminal state worth building now?** Recommend: a minimal close (delete branch/worktree, mark closed, exclude from Land) now; full reopen later. Trade-off: a little state, but prevents zombie accumulation.
4. **Fix the editor or replace it first?** Recommend: the two-line `dirty` fix plus the tuple/object fix before anything else — they unblock the whole loop cheaply. Trade-off: none; both are tiny.
5. **Is live streaming a must-have for the next milestone?** Recommend: yes, fix `/broadcasting/auth` 403 before claiming "logs stream live." Trade-off: if it's hard, a 2-second polling fallback unblocks the UX sooner.
6. **Not tested this pass (needs owner/provider):** agent dispatch with a real LLM key, landing after a passing firing, rebase mid-conflict, mirror sync to a real forge, and email delivery. Recommend a dedicated follow-up once the editor loop is fixed.
