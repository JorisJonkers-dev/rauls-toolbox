# Publication checklist

Everything that must be true before `gh repo create JorisJonkers-dev/rauls-toolbox`, and what to
do right after the first push. State as of 2026-12-15. Sections A and B were done on 2026-12-15: the repository was created
public, the settings were applied, `main` was pushed as one squashed commit, the ruleset was
applied (repository admins may bypass it only through a pull request), the labels and issue
types were created and the issues were opened. Open work lives in issues, not in this file:
section C links each step to its issue. **Owner** marks a step only the owner can do.

## A. Before the repository is created

### Decisions

| Item | State |
| --- | --- |
| Every row of `docs/open-decisions.md` is closed, or has a default and a named trigger | Done 2026-12-15 |
| Engine name chosen, or `nvengine` confirmed as the name to publish under | Done: `nvengine` stays (decision 59) |
| Capture machine chosen ([ADR 0040](adr/0040-oracle-classes-for-original-game-capture.md)) | Owner, tracked in [#52](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/52). Did not block publication. |
| Legal review gate confirmed ([ADR 0043](adr/0043-the-repository-may-be-public-before-the-legal-review.md)) | Done. The review itself was done on 2027-01-01 ([#51](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/51), [ADR 0063](adr/0063-the-legal-review-is-done.md)). |
| Drop list accepted; no freeze (decisions 58 and 60) | Done 2026-12-13 |
| Legal review reads the specs under `specs/tweaks/`: they follow the full extent of one third-party readme (version 9.87: about 1,260 setting keys, reworded, none quoted), whose text is all rights reserved | Decided 2026-12-14: keep the full extent, flag it for the review ([#51](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/51)). Nothing waits for it since 2027-01-01 ([ADR 0063](adr/0063-the-legal-review-is-done.md)). |

### The tree

| Item | State |
| --- | --- |
| Local checks green on both workspaces: fmt, clippy, tests, `cargo xtask lint`, `deps`, `sync-workspace --check`, `codeowners --check`, `features --check`, `agents sync --check`, `ledger check`, `upstream scan-diff`, `cargo hakari verify`, `cargo deny check`, `actionlint` | Done 2026-12-15, on the commit that was pushed |
| Plan digest uses SHA-256 instead of the hand-written hash | Done ([ADR 0030](adr/0030-sha-256-for-digests.md)) |
| The three dated advisory ignores in `deny.toml` are removed, or still justified on the day | Done 2026-12-15 |
| No game data, no image, no marker string outside its three files in the whole history: `cargo xtask guard` over every commit, `cargo xtask upstream scan-diff` from the root commit | Done 2026-12-15; the history is one squashed commit |
| No secret, token, private path or e-mail address other than the sign-off in the history | Done 2026-12-15 |
| Every commit is signed off | Done by the commit hook; check once with `cargo xtask guard --base <root>` |
| `README.md` says: unaffiliated, bring your own game, no binaries yet, how to contribute | Done 2026-12-15 |
| `SECURITY.md` names private vulnerability reporting | Done |
| `CODE_OF_CONDUCT.md` names a contact | Done: it points to the owner's GitHub profile and to "Report content" |
| `.github/CODEOWNERS` names the owner's login | Done (`@ExtraToast`); confirm it is the account that will review |
| `docs/bootstrap-status.md` is current | Done 2026-12-15; the update after publication is [#43](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/43) |

### Prepared, applied after creation

| Item | State |
| --- | --- |
| Labels and issue types script (`.github/project.md`) | Applied 2026-12-15 |
| Ruleset `.github/rulesets/main.json` | Applied 2026-12-15 |
| First issues to open (section C) | Opened 2026-12-15 as issues #2 to #60 |

## B. Creating the repository

Done on 2026-12-15, in this order. The steps stay as a record.

1. Create the repository **public**, empty, no README or licence from the template:
   `gh repo create JorisJonkers-dev/rauls-toolbox --public --description "…"`.
2. Before the first push, set in Settings:
   - Actions, General: allow GitHub's own actions and a named list only; require approval for
     workflows from **all outside collaborators**; workflow permissions **read**; do not let
     Actions create or approve pull requests.
   - Code security: private vulnerability reporting **on**; secret scanning and push
     protection **on**; Dependabot alerts **on** (Renovate makes the pull requests).
   - General: squash merging only; delete head branches; discussions **on** (the digest posts
     there); wiki **off**.
   - Repository variables: `IMPORTS_ENABLED` unset, no runner variables. This keeps
     `imports.yml` and the self-hosted lanes off. `RELEASES_ENABLED`, the repository variable of ADR 0043, was
     never read by a workflow: `release.yml` runs on every push to `main`,
     keeps a release pull request open and needs no variable; the pull request is merged only on the owner's word.
   - No secrets yet.
3. Push `main`, as one squashed commit. This was the one direct push to the default branch.
4. Apply the ruleset: `gh api repos/JorisJonkers-dev/rauls-toolbox/rulesets --input .github/rulesets/main.json`.
   Repository admins may bypass it only through a pull request. From here every change is a
   pull request.

## C. Right after the first push

The last column says what is done, with a run that shows it, and names the issue for what is
left. What waits for GitHub is also listed in `docs/bootstrap-status.md`.

| # | Step | Proves | State and issue |
| --- | --- | --- | --- |
| 1 | Run the label and issue-type script from `.github/project.md`; create the Project | Tickets exist | Labels and issue types: done 2026-12-15. Project: [#45](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/45) |
| 2 | Open a Task, claim it with `/claim`, open a small pull request with `Fixes #n` | `pr.yml` runs green; the claim bot answers; `claim-scope` passes | Done: pull requests are made this way every day ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/51595338152)). The issue forms are left: [#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37) |
| 3 | Fix whatever action inputs were wrong (`docs/ci.md`, unverified points) | Every workflow file is proven | [#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37) |
| 4 | A test pull request with a fake `.esm`, one with a marker string, one across two areas, one with no Task | Each is refused in CI; close them unmerged | Refused so far: one across two areas ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/51485814462)), one whose Task had no claim ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/51402295484)). Left: the `.esm` and the marker string, [#38](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/38) |
| 5 | Land one pull request through the merge queue | Ruleset and queue work | Done 2026-12-15 ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/49553010882)) |
| 6 | Two `/claim` comments at once on one Task; a claim with a short expiry | Exactly one wins; the sweep releases | The sweep: done ([#80](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/80), 2026-12-22). Two claims at once: [#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39) |
| 7 | Enable Pages from Actions; run `pages.yml` | The site deploys | Done 2026-12-15 ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/49503060761)); [#40](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/40) |
| 8 | Install Renovate on the repository; check its first dashboard issue | Presets and the release-age rule are read | [#41](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/41) (Renovate is installed; its dashboard is [#1](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/1)) |
| 9 | Open the Coordination issue of each area and the tracking issue for surviving mutants | Communication channels exist | Coordination issues: not opened yet. Surviving mutants: the nightly run is to open the issue itself, [#236](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/236). The daily digest: [#44](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/44) |
| 10 | Open the first Tasks: one per row of "done in part" and "written" in `docs/bootstrap-status.md`, a few labelled `good-first-task` | Others can start | Done: the issues #2 to #60 |
| 11 | Run the hooks inside a real session of two agent tools | Hooks proven outside tests | [#42](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/42) |
| 12 | Update `docs/bootstrap-status.md`; switch ADR naming to issue numbers for new ADRs | Record is current | [#43](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/43) |

## D. Not at publication

These stay off until their own gate.

| Thing | Gate |
| --- | --- |
| `release.yml`, any binary | The owner's test of a local build; the legal review is done ([ADR 0063](adr/0063-the-legal-review-is-done.md)) |
| Store sign-in and game download in Raul | Nothing any more: the legal review is done ([ADR 0063](adr/0063-the-legal-review-is-done.md)) |
| Self-hosted runners, T3 and T4 lanes | A registered ephemeral runner and the environments of [ADR 0041](adr/0041-self-hosted-runners-never-run-pull-request-code.md) |
| Agent workflows (scout, reviewer, steward) | Owner sets each variable and credential |
| Archiving an old repository | Its catalogue is covered, a release has been out for 30 days, its issues are moved, and the owner says so (decision 60). No repository is frozen. |
| The private analysis repository | Phase 11, and no decompiler before an approved request |
| Reserving a crate name | The engine is named |
