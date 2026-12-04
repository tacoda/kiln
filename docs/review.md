# kiln review — evidence walk (December 4, 2026)

Screenshots live in the review folder (01–17, numbered in walk order).
Account used: Review Raven (raven@kiln.test).

## What was exercised

| # | Use case | Result |
| --- | --- | --- |
| 01 | Registration (duplicate email caught, then success) | works |
| 02 | Journey-first dashboard, empty state | works |
| 03 | Repository page: tabs, copy box, empty states | works |
| 04 | Settings: git token minted, shown once | works |
| 05 | YAML CI (`ci.yml`): two parallel jobs fired and passed | works |
| 06 | Deploy without `environment:` key ran ungated | see finding 1 |
| 07–10 | Deploy gate with `environment: production`: held, approval ran the deploy, journey recorded it | works |
| 12–14 | Issue → change request from issue: branch cut, worktree attached, whole-thing page | works |
| 15 | Firing on the change branch (via trunk push) | works, see finding 4 |
| 16–17 | Landing fast-forwarded the trunk, branch deleted, journey feed shows the full story | works |

## Findings

1. **Unknown workflow keys are silently ignored.** `deploy: production` in a
   job (instead of `environment: production`) turned the deploy job into an
   ordinary job and it shipped without a gate. A typo'd `environment:` is a
   dangerous mistake to hide. Workflows should reject unknown keys, or
   unknown job-level keys should fail the parse loudly.
2. **Worktree commits never fire CI.** Committing in the attached worktree
   moves the branch without a push, so `AfterPush` never sees it and the
   change request can never become landable — the tests even create the
   Build rows by hand. The change request needs a "run checks" action (or an
   auto-fire when an agent session finishes in the worktree).
3. **Worktrees were created inside the bare repository.** `storage_path`
   returns a base-relative path and `git worktree add` resolved it against
   the repo directory. Fixed in `worktree_dir` (absolute paths now).
4. **The "no CI/CD setup" warning doesn't know about workflow files.** A
   repository whose CI lives in `.github/workflows/ci.yml` still shows the
   no-CI warning if `commands` is empty; `has_ci` should read the workflow
   files too.

## What works well

The journey-first dashboard is the strongest screen: after one walk the
feed reads like the story of the repository, exactly as the plan describes.
The landing flow's guarantees hold end to end — the trunk commit is
byte-for-byte the passing one.
