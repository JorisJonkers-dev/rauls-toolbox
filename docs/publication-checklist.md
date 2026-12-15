# Publication checklist

Everything that must be true before `gh repo create JorisJonkers-dev/rauls-toolbox`, and what to
do right after the first push. State as of 2026-12-13. **Owner** marks a step only the owner
can do.

Creating the repository and pushing `main` need the owner's explicit word each time.

## A. Before the repository is created

### Decisions

| Item | State |
| --- | --- |
| Every row of `docs/open-decisions.md` is closed, or has a default and a named trigger | To do: apply the edits of the two research notes of 2026-12-13 |
| Engine name chosen, or `nvengine` confirmed as the name to publish under | Owner |
| Capture machine chosen ([ADR 0040](adr/0040-oracle-classes-for-original-game-capture.md)) | Owner. Does not block publication. |
| Legal review gate confirmed ([ADR 0043](adr/0043-the-repository-may-be-public-before-the-legal-review.md)) | Owner |
| Drop list accepted; no freeze (decisions 58 and 60) | Done 2026-12-13 |
| Legal review reads the specs under `specs/tweaks/`: they follow the full extent of one third-party readme (version 9.87: about 1,260 setting keys, reworded, none quoted), whose text is all rights reserved | Owner. Decided 2026-12-14: keep the full extent, flag it for the review. |

### The tree

| Item | State |
| --- | --- |
| Local checks green on both workspaces: fmt, clippy, tests, `cargo xtask lint`, `deps`, `sync-workspace --check`, `codeowners --check`, `features --check`, `agents sync --check`, `ledger check`, `upstream scan-diff`, `cargo hakari verify`, `cargo deny check`, `actionlint` | To do: run once more on the final commit |
| Plan digest uses SHA-256 instead of the hand-written hash | To do: one dependency change |
| The three dated advisory ignores in `deny.toml` are removed, or still justified on the day | To do |
| No game data, no image, no marker string outside its three files in the whole history: `cargo xtask guard` over every commit, `cargo xtask upstream scan-diff` from the root commit | To do |
| No secret, token, private path or e-mail address other than the sign-off in the history | To do: one scan of `git log -p` |
| Every commit is signed off | Done by the commit hook; check once with `cargo xtask guard --base <root>` |
| `README.md` says: unaffiliated, bring your own game, no binaries yet, how to contribute | To do: read once as a stranger |
| `SECURITY.md` names private vulnerability reporting | Done |
| `CODE_OF_CONDUCT.md` names a contact | Done: it points to the owner's GitHub profile and to "Report content" |
| `.github/CODEOWNERS` names the owner's login | Done (`@ExtraToast`); confirm it is the account that will review |
| `docs/bootstrap-status.md` is current | To do |

### Prepared, applied after creation

| Item | State |
| --- | --- |
| Labels and issue types script (`.github/project.md`) | Written |
| Ruleset `.github/rulesets/main.json` | Written, field names unverified |
| First issues to open (section C) | Listed below |

## B. Creating the repository (owner says go)

In this order. Nothing here is undone easily once others have seen it.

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
   - Repository variables: `RELEASES_ENABLED` unset, `IMPORTS_ENABLED` unset, no runner
     variables. This keeps `release.yml`, `imports.yml` and the self-hosted lanes off.
   - No secrets yet.
3. Push `main`. This is the one direct push to the default branch; it needs the owner's word.
4. Apply the ruleset: `gh api repos/JorisJonkers-dev/rauls-toolbox/rulesets --input .github/rulesets/main.json`.
   From here every change is a pull request.

## C. Right after the first push

Each of these is a pull request or a setting, in order. Each proves one row of "Checks that
wait for GitHub" in `docs/bootstrap-status.md`.

| # | Step | Proves |
| --- | --- | --- |
| 1 | Run the label and issue-type script from `.github/project.md`; create the Project | Tickets exist |
| 2 | Open a Task, claim it with `/claim`, open a small pull request with `Fixes #n` | `pr.yml` runs green; the claim bot answers; `claim-scope` passes |
| 3 | Fix whatever action inputs were wrong (`docs/ci.md`, unverified points) | Every workflow file is proven |
| 4 | A test pull request with a fake `.esm`, one with a marker string, one across two areas, one with no Task | Each is refused in CI; close them unmerged |
| 5 | Land one pull request through the merge queue | Ruleset and queue work |
| 6 | Two `/claim` comments at once on one Task; a claim with a short expiry | Exactly one wins; the sweep releases |
| 7 | Enable Pages from Actions; run `pages.yml` | The site deploys (tally steps skipped until tally moves in) |
| 8 | Install Renovate on the repository; check its first dashboard issue | Presets and the release-age rule are read |
| 9 | Open the Coordination issue of each area and the tracking issue for surviving mutants | Communication channels exist |
| 10 | Open the first Tasks: one per row of "done in part" and "written" in `docs/bootstrap-status.md`, a few labelled `good-first-task` | Others can start |
| 11 | Run the hooks inside a real session of two agent tools | Hooks proven outside tests |
| 12 | Update `docs/bootstrap-status.md`; switch ADR naming to issue numbers for new ADRs | Record is current |

## D. Not at publication

These stay off until their own gate.

| Thing | Gate |
| --- | --- |
| `release.yml`, any binary | Legal review (ADR 0043), and the owner's test of a local build |
| Store sign-in and game download in Raul | Legal review |
| Self-hosted runners, T3 and T4 lanes | A registered ephemeral runner and the environments of [ADR 0041](adr/0041-self-hosted-runners-never-run-pull-request-code.md) |
| Agent workflows (scout, reviewer, steward) | Owner sets each variable and credential |
| Archiving an old repository | Its catalogue is covered, a release has been out for 30 days, its issues are moved, and the owner says so (decision 60). No repository is frozen. |
| The private analysis repository | Phase 11, and no decompiler before an approved request |
| Reserving a crate name | The engine is named |
