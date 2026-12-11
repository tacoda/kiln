# Kiln — Product review (PM / product strategist)

## Verdict

Kiln is a credible, technically honest proof of a browser-first, git-backed change system, but it is a single-user tool wearing a team-product costume. The core loop — open a change request, edit in a browser worktree, commit fires checks, land only on a passing firing — is real and ships. What is not there is the social and activation layer that would make anyone other than the builder use it after week two: there is no way to add a teammate, no onboarding, no managed/default agent, and the two headline differentiators (the "floor plan" and the kiln visual language) are, respectively, Rust-only heuristics and mostly placeholder art. The dashboard also still leads with the exact cross-repo event feed the plan voted to remove. For a solo Rust developer who wants local control and is willing to wire their own LLM key, this is interesting. For a team, or a non-Rust shop, or a browser-only user, the value collapses quickly. The thesis (evidence-before-landing, workflows/agents as one object, self-hosted) is sound and partially proven; the smallest product that proves it needs to be scoped to "one person + one agent on one repo," not six parallel surfaces.

## Top findings

1. **No way to add a collaborator or grant a role — multi-user is effectively dead code.**
   - Severity: **blocker**
   - Evidence: `src/models/membership.rs` defines `Role { Admin, Write, Read }`; `src/routes/web.rs` has no member/invite/role route; a grep shows `Membership` is only ever *read* (fanned out in `src/actions/record_journey.rs`, `handle_inertia_requests.rs`) and only ever *created* in the test factory (`MembershipFactory`). The `kiln/person` step's `with.role` (`src/workflows/definition.rs:451`) is real, but the role it checks can only exist via a hand-inserted DB row.
   - User impact: any team. A second account can comment but cannot approve, land, run, or be the accountable person on a gate. The "who must approve" story is single-user only.
   - Recommendation: add an "add member" route/UI on the repository page (email + role), reusing the existing model. This is the one feature that unlocks the collaboration and review narrative.
   - Effort: **M**

2. **Dashboard still leads with the cross-repo "journey" feed the plan explicitly killed.**
   - Severity: **high**
   - Evidence: `docs/plan.md` decisions 2 and 3 ("Dashboard home, not a feed"; "the event log… moves to the repository page"). Shipped `/` (aria snapshot `/tmp/kiln-review/shots/dashboard.aria.txt`) shows, in order: open change requests → notifications → **"journey — Everything that happens to your changes, as it happens"** (a live cross-repo feed) → an inline multi-field New repository form → the repositories list, below the fold.
   - User impact: every returning user. The home is still the feed-plus-form the plan rejected; the "one-glance access to repositories" decision is not shipped.
   - Recommendation: make repositories + open changes the first screen, move the feed into the repository page (it already exists there as "the coal bed"/history), and move "New repository" behind a button on its own screen.
   - Effort: **M**

3. **The "interactive floor plan" differentiator is Rust-only and textual, not semantic.**
   - Severity: **high**
   - Evidence: `src/support/code_plan.rs` — edges are built only from `path.ends_with(".rs")` files, via `mod_name(line)` and `use_crate_path(line)` string matching; `execution_paths` is a BFS up `use`/`mod` edges with a depth-8 bound. Non-Rust repos get a flat directory/file listing with no edges.
   - User impact: every non-Rust user, and every Rust user reviewing anything beyond module wiring. The plan view (R15, "renders the code as an interactive C4-style diagram… routes a request actually takes") overclaims: it shows `mod`/`use` topology, not call graphs, and is blank for JS/Python/TS shops.
   - Recommendation: either (a) scope the plan claim to "Rust module map" and cut the C4/execution-path language, or (b) ship a language-agnostic file/directory map now and treat true call-graphs as out of scope. Do not market it as the floor plan until it covers at least one non-Rust language.
   - Effort: **M** (to rescope) / **L** (to generalize)

4. **The signature visual language (R8) is mostly placeholder.**
   - Severity: **high**
   - Evidence: repository page aria (`/tmp/kiln-review/shots/deep/repositories_4.aria.txt`): "the chamber" renders as `the fire is cold · 0 loads` / "an empty chamber"; "the coal bed" renders as two plain text links `#9`, `#8` — not the "horizontal strip of embers" R8 specifies. Cones appear as `img` alt-text statuses; the heat dial exists as a component (`components/heat_dial.tsx`) but the R8 "kiln cross-section chamber" and "coal bed strip" are not built.
   - User impact: the plan's own done-when ("a GitHub user recognizes instantly that this is something else") fails. The differentiation currently reads as amber-and-mono reskin, not metaphor-native.
   - Recommendation: decide now whether the kiln visual identity is load-bearing. If yes, invest in chamber + coal-bed strip + cone states before marketing; if no, cut R8 to a simple consistent dark theme and stop implying the art is a differentiator.
   - Effort: **M/L**

5. **Stale guidance teaches the exact workflow the product claims to remove.**
   - Severity: **medium**
   - Evidence: a change request with no commits shows "No firings yet — push to change/2" (`/tmp/kiln-review/shots/deep/change-requests_5.aria.txt`). Commits in the worktree now auto-fire checks (`src/http/handlers/change_request_files.rs:204`, `fire_change_checks`), so "push" is wrong and re-anchors users on the local-git path.
   - User impact: new users mid-flow. The single most important message on a fresh change request contradicts the pivot.
   - Recommendation: change to "No firings yet — commit in the worktree to fire checks."
   - Effort: **S**

6. **No onboarding; a novel paradigm drops you into a wall of fields.**
   - Severity: **medium**
   - Evidence: after `/register`, the user lands on `/` with a seven-field "New repository" form inline (name, description, build commands, import URL, mirror type/owner/token/branch) and no walkthrough, sample repo, or "what is this" (aria: `/tmp/kiln-review/shots/dashboard.aria.txt`). R8's done-when is "a stranger lands on the dashboard and can follow the journey without instruction" — nothing here helps them.
   - User impact: every first-time user; time-to-first-value is dominated by form-filling and guessing the workflow-file format.
   - Recommendation: one-click "create a sample repo" that pre-seeds a starter `.kiln/workflows/ci.toml` and a demo change request, so a stranger can watch a firing pass in under a minute.
   - Effort: **M**

7. **Bootstrap of CI still requires the terminal, undercutting "nothing local is required."**
   - Severity: **medium**
   - Evidence: the starter workflow is written by a CLI — README `laravel kiln:init <repository> "cargo test" "npm run build"` — and the New repository form's "build commands" textarea is the only in-browser path. A browser-only user cannot author a TOML workflow without hand-typing it into the file tree.
   - User impact: browser-only users (the pivot's target) cannot reach a passing firing without leaving the product or hand-writing TOML.
   - Recommendation: generate the starter workflow from the New repository form's build commands (already captured) and write it into the new repo automatically.
   - Effort: **S/M**

8. **No sustainability or "why switch" story for a free MIT tool.**
   - Severity: **medium**
   - Evidence: README and `docs/plan.md` position against GitHub/Codeberg/Forgejo/Graphite on "self-hosted + browser-first + agents in the same worktree," but mirroring means kiln is complementary, not a replacement; the floor plan is Rust-only (finding 3); agents require each user to supply an Anthropic/OpenAI key (Settings, aria `settings.aria.txt`), so there is no turnkey agent experience. No monetization, hosting, or service path is described.
   - User impact: the owner. "Free, self-hosted, MIT" has no durability or funding story, and "why switch from Codeberg/Forgejo" is not answered for the mainstream case.
   - Recommendation: answer this explicitly (owner decision below) and pick one wedge segment where the differentiation is actually durable — most plausibly "solo/small-team Rust and infra maintainers who want agent-in-the-loop changes without a SaaS."
   - Effort: **S** (decision) / n/a

9. **Table stakes that are missing and will stall adoption.**
   - Severity: **medium**
   - Evidence (all from `src/routes/web.rs` and page inventory `resources/js/pages/`): no member management (see 1); no org/team; no assignee/label/milestone on issues; no pull-request-style review request or approval threading (diff comments exist but there is no "request review"); no branch protection; no code search (search covers agent transcripts and step logs only, `src/http/handlers/search.rs`); no mobile layout (fixed 3xl shell, nav not responsive).
   - User impact: teams evaluating against GitLab/Forgejo/Graphite hit walls in the first hour.
   - Recommendation: treat member management + a review-request gesture as the only two required for a usable v1; explicitly cut assignees/labels/milestones/branch-protection.
   - Effort: **M**

10. **Hardcoded trunk branch name is a correctness smell.**
    - Severity: **low**
    - Evidence: `src/http/handlers/repositories.rs:130` reads workflow files from `"main"` literally; a repo whose default branch is `master` or `trunk` will show the "risk: no CI/CD setup" warning incorrectly and miss its workflows.
    - User impact: anyone importing a repo with a non-`main` default branch.
    - Recommendation: read `repository.default_branch` (the model already carries it) instead of the literal.
    - Effort: **S**

11. **Claim drift between docs and shipped state.**
    - Severity: **low**
    - Evidence: `docs/plan.md` says "48 tests and counting"; the tree has ~95 `#[…test]` annotations (`grep -c`). README's "What works" list is long and mostly true, but it leads with surfaces ("everything is a workflow", "the log house", "duty agents") whose UI is thin relative to the prose — e.g. the dashboard still shows a "journey" section (finding 2) and the repository tabs `runs`/`workflows` are client-side `useState` with no shareable URL (deep-link to `/repositories/4/runs` returns 404).
    - User impact: evaluators who trust the README overstate what they get.
    - Recommendation: a one-pass README/plan scrub against the shipped routes and pages, and make the repository tabs real routes or drop the deep-link expectation.
    - Effort: **S**

## What works well

- The landing guarantee is real and byte-exact: a change request lands only on the exact passing commit (`change_request_lands.rs`; verified in the Dec 4 review and still present), and the case-file evidence ("decided on firing #9 and review run #1") is cited in the history record.
- Commit-fires-checks is genuinely fixed: `change_request_files.rs:204` calls `fire_change_checks` directly, closing the Dec 4 finding 2 without ceremony.
- The workflow model is a real, strict TOML parser: unknown keys, bad cron, missing `with.prompt`/`with.message`, and bad person-step roles all fail loudly with the file/name named (`definition.rs`), and `kiln/person`, schedule, and typed manual inputs are all implemented — more substance than the typical demo.
- The floor plan component (`ChangeRequests/Plan.tsx`) is a serious, non-trivial piece of UI — room ordering, measured edge drawing, changed-room glow — even if its input data is Rust-only (finding 3).
- The "everything is a workflow" idea is actually honored in code: scripts (`run`), agents (`uses = "kiln/agent"`), and human checkpoints (`uses = "kiln/person"`) share one step/pipeline record, not three subsystems.

## Missing features / simplifications not done

| Feature | Why it matters | Smallest viable version | Effort |
|---|---|---|---|
| Member/role management | Unlocks team review, approvals, gates | "Add member" (email + role) on repo page | M |
| Starter workflow in-browser | Browser-only users can reach a green firing | Auto-write `ci.toml` from the build-commands form | S/M |
| Onboarding sample repo | Time-to-first-value | One-click demo repo with a pre-seeded firing | M |
| Review request / approval threading | Teams need a "please review" gesture | A "request review" button that notifies a named member | S |
| Managed/default agent | Agents are the durable edge, but need per-user keys | A server-default provider with a cap, or clear "bring your key" first-run | L |
| Non-Rust floor plan | The differentiator can't be Rust-only | Language-agnostic file/dir map, edge-free | M |
| Real chamber + coal-bed art | The brand metaphor is currently text | Cone states + ember strip on the repo page | M/L |
| Shareable repo-tab URLs | Deep-linking runs/workflows/deploy | Make tabs routes or `?tab=` persisted | S |
| Team/org + branch protection | Table stakes for orgs | Explicitly cut for v1 | — |

## Code / feature smells (product-relevant)

- `Membership` model and `Role` exist with no write path — a classic "schema ahead of UI" smell that makes the review/approval narrative appear shipped when it is not (finding 1).
- The dashboard renders a live cross-repo feed and a seven-field form on the same screen as the navigation hub — three jobs on one page, none done well (finding 2/6).
- Repository tabs are `useState`-only (`Repositories/Show.tsx`) — state is not in the URL, so `runs`/`workflows`/`deploy` are undiscoverable and unlinkable (finding 11).
- `"main"` is hardcoded in the CI-detection path (`repositories.rs:130`) — a silent wrong-result bug for non-`main` trunks (finding 10).
- The plan/README use "journey" and "history" inconsistently with the UI ("journey" still on the dashboard, "the coal bed" on the repo page), signaling the pivot is half-applied.

## Questions / decisions for the owner

1. **Who is the beachhead user?** Recommended answer: solo and small-team Rust/infrastructure maintainers who want self-hosted agent-in-the-loop changes. Trade-off: narrows the pitch but makes the floor plan and the agent story load-bearing instead of cosmetic.
2. **Is the kiln visual identity (R8) load-bearing or a nice-to-have?** Recommended: load-bearing only after the chamber/coal-bed/cone art is real; until then, present a simple consistent dark theme and stop implying the art differentiates. Trade-off: without it you lose the "instantly not-GitHub" signal; with it you spend weeks on art before function.
3. **Is the floor plan in scope for v1 across languages, or is it a Rust-only demo?** Recommended: ship a language-agnostic map now and rescope the C4/execution-path claims. Trade-off: a truthful generic map is less exciting but doesn't overpromise.
4. **What is the monetization/sustainability model?** Recommended: decide now (e.g. MIT core + paid hosted/agent tokens later) so features can be sequenced around it. Trade-off: "free forever" is honest but has no durability story.
5. **Is multi-user (members/roles) required before anyone real uses this?** Recommended: yes, it is the first unlock. Trade-off: it is ~2–3 days of work but without it the approval/review claims are single-user only.
6. **Can we cut the mirroring, import, deploy, and duty-agent surfaces to sharpen v1?** Recommended: keep import + mirror (cheap and credible), defer duty agents and schedule to post-v1. Trade-off: breadth looks impressive but dilutes the "one person, one agent, one repo" proof.
