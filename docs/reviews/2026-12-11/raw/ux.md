# Kiln UX review — product designer (2026-12-11)

## Verdict

Kiln's identity is its best asset and it is only half delivered. The
kiln/cone/coal-bed/chamber metaphor is genuinely distinctive — cones, chamber,
and coal bed are specific, real, and immediately tell a GitHub user this is
something else. But the metaphor is a skin over an app still organized like a
git forge, and two of the three core browser-first actions are broken in the
live build. A GitHub transplant can read the repository page and the
change-request "case file" without docs, but they cannot do the headline thing
— edit a file and commit it in the browser — because the file tree renders
empty and the Save button never enables. The visual language is split between
two palettes (cold zinc shell vs warm clay pages), so plan.md R8's "read like
the site" is only partly met. This is a working change system with a memorable
wrapper, not yet a product a stranger can operate end to end.

Method: coach@kiln.test at http://127.0.0.1:8000, desktop 1440x900 and mobile
390x844. This model cannot see images, so I relied on ARIA snapshots, rendered
DOM, computed properties, and the React sources rather than pixel inspection.
Fresh screenshots: `/tmp/kiln-review/shots/{dashboard,settings,search}.png`,
`/tmp/kiln-review/shots/deep/*`, `deep2/*`, `mobile/*`. *Inference* labels
claims I could not observe end-to-end.

---

## Top findings

### 1. Blocker — The file tree renders empty; you cannot pick a file to edit
**Evidence:** `/change-requests/5/files` HTML shows two file-tree buttons with
no text (`<button class="w-full truncate ..."></button>`). The page's Inertia
props carry `files: [['.kiln/workflows/ci.toml', 110, True], ['README.md', 36,
True]]` — an array of tuples — while `ChangeRequests/Files.tsx:38` reads
`files.find(file => file.path === path)` and renders `{file.path}`. The
backend contract is `Vec<(String, u64, bool)>`
(`src/support/worktree.rs`, `pub async fn files(...)`); the frontend expects
`{path, size, is_text}` objects. Every `file.path` is `undefined`, so buttons
are empty and the picker is unusable; binary detection never fires either.
**User impact:** every user who opens the Files tab; the R10 "browser-first"
editor has no way to select a file except the URL query string.
**Recommendation:** serialize `files` as objects in `change_request_files.rs`
or deserialize tuples in `Files.tsx`. One-line contract fix either side; add a
test asserting the tree lists file names.
**Effort:** S

### 2. Blocker — "Save to worktree" never enables; edits cannot be saved
**Evidence:** `Files.tsx:54` declares `const [dirty, setDirty] =
useState(false)`; the only call is `setDirty(false)` (line 164). The editor's
`onChange={setContent}` never sets dirty, and `setDirty(true)` appears nowhere.
Save is `disabled={processing || !path || binary || !dirty}`. Live test: loaded
`/change-requests/5/files`, clicked CodeMirror, typed "HELLO_UX_TEST_XYZ" —
before and after, `{"t":"Save to worktree","d":true}` and the "unsaved"
indicator never appeared (`dirtytest2.js`).
**User impact:** the pivot's central loop — "fix a file in the browser, press
commit, watch checks fire" — is broken at the save step.
**Recommendation:** set `dirty` true when content diverges from the last
loaded value (track `savedContent`, or set it in `onChange`).
**Effort:** S

### 3. High — The floor plan (R15) is unreachable
**Evidence:** `grep` for `/plan`, `the plan`, `plan →` across `resources/js/`
returns only `Plan.tsx`'s own empty state. The change-request page links only
to `/files` and `/diff` (`ChangeRequests/Show.tsx`); the command palette has no
plan destination. The route exists (`src/routes/web.rs`,
`route.get("/change-requests/{change_request}/plan", ...)`).
**User impact:** the single most distinctive R15 differentiator is an orphan
page; nobody finds it, and the case file never shows it as evidence.
**Recommendation:** add a "plan" link on the request page next to diff and
worktree, plus a palette entry — or delete the page if it is not shipping.
**Effort:** S

### 4. High — Mobile is broken: no responsive shell; every page overflows
**Evidence:** `app_layout.tsx` renders `<aside class="fixed inset-y-0 left-0
w-56 ...">` with no breakpoint or collapse; `<main class="ml-56 px-8 py-10">`
never collapses. At 390x844, measured `scrollWidth > clientWidth` on every
page: `/repositories/4` = 749 vs 390, `/change-requests/5` = 429,
`/change-requests/5/files` = 736, `/builds/9` = 498, `/settings` = 404
(`mobile.js`). The full sidebar paints over content at 390px.
**User impact:** anyone on a phone — the stated "phone to production" pitch —
cannot use the app without two-finger horizontal scrolling.
**Recommendation:** collapse the sidebar to a drawer/top bar under a
breakpoint, and fix grids that force min-width (e.g. `grid-cols-[240px_1fr]`).
**Effort:** M

### 5. High — Two visual design systems run side by side; R8 is half done
**Evidence:** the shell, Dashboard, Repositories/Show, ChangeRequests/Show,
Builds/Show, and login/register use cold zinc (`bg-zinc-950`, `border-zinc-800`)
with default mono; Files, Diff, and Search use the warm kiln tokens
(`bg-kiln-bg #120e0b`, `text-kiln-text #ece4da`, `kiln-border #322619`) from
`app.css`. `app.css` sets a warm body background that the shell overrides. The
same Cone/HeatDial pair sits on both palettes.
**User impact:** the brand never coheres; the "this is something else" signal
is diluted on the most-used screens (dashboard, repository, change request).
**Recommendation:** make the kiln palette the only theme and migrate the zinc
surfaces in the shell and core pages; keep zinc only as a cold "off" state.
**Effort:** M

### 6. High — Low-contrast metadata everywhere (zinc-600 = 2.57:1)
**Evidence:** computed contrast on `#09090b`: `zinc-600 #52525b` = 2.57:1,
`zinc-500 #71717a` = 4.12:1 — both below WCAG AA 4.5:1 for normal text. These
tokens are used for timestamps, SHAs, bylines, helper copy, the `⌘K` hint, and
the sidebar email (`Dashboard.tsx`, `Repositories/Show.tsx`,
`ChangeRequests/Show.tsx`). The warm `kiln-muted #8a7a6b` on surface is 4.42:1
— borderline.
**User impact:** older users and dim screens cannot read the metadata that
carries the evidence story; the most informative text is the dimmest.
**Recommendation:** raise muted/meta tokens to ~4.6:1 (e.g. `zinc-400` /
`kiln-dim`) and reserve the darkest gray for disabled or decorative text.
**Effort:** S

### 7. Medium — The dashboard still shows the "journey" feed and buries repositories
**Evidence:** `Dashboard.tsx` renders, in order: open change requests,
notifications, **journey** (12 events), **New repository form**, then
**Repositories** last (`dashboard.aria.txt`). R11 locked in three sections and
moved the event log to the repository page. Repositories — the primary
navigation — are below the fold and after a creation form.
**User impact:** returning users reach repositories slower than the old
feed-first design; the one-glance dashboard R11 promised did not ship.
**Recommendation:** delete the journey section from the dashboard, move "New
repository" behind a button/secondary page, and put repositories first.
**Effort:** S

### 8. Medium — Every input is label-less and errors are not associated
**Evidence:** login/register, dashboard create, repository issues/change
requests, worktree new-file/commit/console, and settings all use `placeholder`
with no `<label>`, `aria-label`, or `htmlFor`. Validation errors render as
`<p class="text-xs text-red-400">` with no `aria-describedby`/`aria-invalid`
(`Login.tsx`, `Register.tsx`). ARIA snapshots announce inputs only as generic
"textbox" with placeholder text.
**User impact:** screen-reader users cannot tell fields apart once a
placeholder disappears on focus; error text is never announced.
**Recommendation:** add real labels (visible or sr-only) and wire
`aria-describedby` to error messages.
**Effort:** M

### 9. Medium — The change-request page is doing too much; editing entry points are hidden
**Evidence:** `ChangeRequests/Show.tsx` stacks eight sections (checks,
discussion, approvals, agents, journey) plus rebase and land buttons. The
worktree and diff links — the two actions a developer needs most — live inside
the "agents" section. The disabled Land button's reason is only in a `title`
attribute, invisible on hover and unreadable on touch.
**User impact:** new users cannot find the editor or the diff; reviewers
scroll a wall to reach the land decision.
**Recommendation:** promote worktree/diff to a primary tab bar; collapse
journey into a link; render the `evidence` string as visible text next to Land.
**Effort:** S

### 10. Medium — Build page shows Cone + HeatDial for the same fact; the dial is decorative
**Evidence:** `Builds/Show.tsx` renders both `<HeatDial ... label="firing #12:
succeeded"/>` and `<Cone ... label="firing #12: succeeded"/>` in the header,
plus a cone per step. R8 defines the dial as the running-firing progress
meter, but here it duplicates the cone and adds no information.
**User impact:** redundant decoration dilutes the metaphor and adds noise on
the page that must communicate check evidence clearly.
**Recommendation:** show the dial only while `running`, keep the cone for
terminal status; remove the duplicate.
**Effort:** S

### 11. Medium — No file delete/rename, and "retire" is a one-click destructive action
**Evidence:** `Files.tsx` offers only create-file, save, commit, and console —
no delete or rename, contradicting R10 ("New files and renames are supported;
deleting asks first"). In `Repositories/Show.tsx`, "retire" is a bare
`<button>` inside a DELETE form with no confirmation or "what happens to
secrets" note.
**User impact:** users cannot clean up a mistaken file from the browser; an
accidental retire silently deletes an encrypted deploy target.
**Recommendation:** add delete/rename in the tree (delete with confirm); add a
confirm or warning to retire.
**Effort:** M

### 12. Low — Copy and terminology drift from the locked-in decisions
**Evidence:** the login page says "A free, self-hosted **git forge** that runs
your builds and agents" (`Login.tsx`), contradicting plan.md decision 6 ("Not
a public forge"). The sessions list shows "0 tokens" for a succeeded session
(`sessions.aria.txt`), which reads as broken rather than "not metered." The
dashboard H1 is "dashboard" while the identity pushes "kiln."
**User impact:** mixed messages at the exact moment a stranger forms an
impression.
**Recommendation:** reconcile the tagline ("a git-based change system"), hide
or relabel 0/unknown token counts, and match page titles to the kiln voice.
**Effort:** S

---

## What works well

- **The metaphor components are good.** `Cone` (cone.tsx) maps
  stood/bent/slumped geometry to pending/passed/failed and labels each SVG
  (`role="img"`, `aria-label`, `<title>`). `Chamber` and `CoalBed` are
  specific, not decorative reskins — open change requests as loads, firings
  glowing by recency. This is where "instantly not GitHub" is true.
- **The command palette is a real keyboard surface.** `command_palette.tsx`
  implements ⌘K/Ctrl-K, arrow navigation, Enter, Escape; it is global and
  reaches repositories, change requests, diffs, worktrees, and runs.
- **The evidence gate is readable.** The change-request page computes
  `evidence` ("no firing yet", "firing #N succeeded · review satisfied") and
  disables Land with a title naming the reason; the disabled logic is correct
  even though the reason is only on hover.
- **Empty states are consistent and on-voice.** `EmptyState` and the
  kiln-flavored copy ("an empty chamber — open a change request to load the
  kiln", "a cold kiln — no firings yet") carry the brand and the next action.
- **The diff is honest.** "nothing changed yet — edit a file in the worktree"
  appears when empty, and line numbers show with add/del markers.

---

## Missing features / simplifications not done

| Feature | Why it matters | Smallest viable version | Effort |
|---|---|---|---|
| File delete/rename in the tree | R10 promised it; users cannot clean a mistaken file | Delete affordance + confirm | S |
| Responsive app shell | The phone-to-production pitch fails on phones | Sidebar to drawer under 768px | M |
| Labels + error association on forms | Screen readers and sighted users need field identity | `<label>`/sr-only + `aria-describedby` | M |
| Plan page reachability | R15's flagship feature is an orphan | "plan" link + palette entry | S |
| Land-block reason as visible text | Tooltips are the only source of the reason | Render `evidence` next to Land | S |
| Keyboard access to diff line comments | Line comments are mouse-only (`onClick` on a div) | Button/role per line or a keyboard-addable form | M |
| Loading/error states for fetches | Editor fetch has loading but no error; failures silently become "" | Fetch-error message with retry | S |
| Tab semantics on repository tabs | Buttons are not links and lack `role="tablist"` | `tablist`/`tab`/`tabpanel` + `aria-selected` | S |
| Active nav state | Users cannot tell where they are in the sidebar | `aria-current="page"` + accent on current link | S |

---

## Code / feature smells (UX-relevant)

- **`coal_bed.tsx:43` references an undefined `status` variable** in the
  box-shadow template (`...${status === 'succeeded' ? '' : '66'}`); the
  compiled bundle still contains the bare reference. The intended "failed
  embers glow with reduced alpha" never applies. *Inference:* the intent was
  `ember.status`.
- **`Files.tsx` contract drift** (finding 1) and the **`dirty` never-set
  state** (finding 2) are both symptoms of an editor built but never exercised
  against the real API.
- **Nested `<main>` landmarks.** `Files.tsx`, `Diff.tsx`, `Search.tsx`, and
  Sessions each render their own `<main>` inside the shell's `<main>`
  (`app_layout.tsx`), producing two main landmarks per page (visible in ARIA
  snapshots as `main: main:`).
- **Two palettes** (finding 5) means status colors, borders, and type do not
  match between the shell and the new pages.

---

## Questions / decisions for the owner

1. **Which palette wins?** Recommend the warm kiln palette everywhere (kill
   the zinc shell). Trade-off: a full-surface restyle (~1–3 days) vs living
   with a two-tone app.
2. **Is the editor or the floor plan the must-ship?** The editor is broken
   (findings 1–2) and the plan is orphaned (finding 3). Recommend fixing the
   editor first — it is the thesis — and linking or removing the plan page
   this cycle.
3. **Do we support mobile now?** Recommend yes-for-read (repo/change/build
   readable) but not full editing. Trade-off: responsive shell work vs
   desktop-only until the metaphor is complete.
4. **Keep the journey feed on the dashboard?** Recommend remove (R11 already
   says so); the repository page owns history.
5. **"Git forge" vs "change system" on the login tagline?** Recommend "change
   system"; the current tagline invites the comparison the product rejects.
6. **Is file delete/rename in scope?** Recommend yes (small, and R10 promised
   it); it rounds out the editor loop.
