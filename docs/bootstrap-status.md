# Bootstrap status

The repository was built locally until every in-scope step of phases 0 to 6 of
[PLAN.md](PLAN.md) was written and every check that can run locally passed (decision 29). It was
published on 2026-12-15. This file records the state; open work lives in issues, and the rows
below link to them. It is deleted when the last row is done ([#43](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/43) brings it up to date).

Status words: **done** (the check passed), **written** (the files exist; the check needs
GitHub), **open** (not started), **deferred** (waits for the owner), **out** (not in this run).

## Steps

| Step | Status | Evidence or what is missing |
| --- | --- | --- |
| 0.1 Rules and core documents | done | `LICENSE`, `README.md`, `LEGAL.md`, `CONTRIBUTING.md`, `AGENTS.md`, `CLAUDE.md` |
| 0.2 Game-data guard, hook, DCO | done locally | `cargo xtask guard`: a `.esm`, a 50 MB file and a PNG are refused; an allow-listed PNG passes; a commit without a sign-off is refused; a trailer changes nothing. The hook shims arrive with step 4.1. |
| 0.3 ADRs and open decisions | done | `docs/adr/0001` to `0033` and `0040` to `0043`, `docs/open-decisions.md`. No decision is open: plan decisions 1 to 60. |
| 0.4 Freeze the old repository | dropped | Decision 60: no freeze |
| 1.1 Workspaces and folders | done | Root and `engine/` workspaces build; every top-level folder has a README. Bevy 0.20 without default features in the engine workspace. |
| 1.2 `areas.toml`, `xtask deps`, `lint`, `sync-workspace`, CODEOWNERS | done | All pass on the tree. Unit tests prove that a wrong family edge and a root crate resolving `bevy` are refused. `affected` walks reverse dependencies itself instead of using determinator; revisit if feature-level precision is needed. |
| 1.3 First crates | done | 12 crates, each with a README and passing tests, offline, on macOS |
| 1.4 Testkit generator and reader test | done | `nvdata-testkit` writes a plugin; `nvdata-esm` reads it |
| 1.5 `deny.toml`, `workspace-hack` | done | `cargo deny check` passes for both workspaces, with three dated ignores for serde_json (see `deny.toml`); `cargo hakari verify` passes. `workspace-hack/` sits at the root, next to `xtask/`, and is listed beside the `crates/*` pattern. |
| 2.1 `pr.yml` | written | Runs green on pull requests; the points left to prove are in [#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37) |
| 2.2 CI caches and profile | written | `.github/actions/setup`, `.config/nextest.toml`, `[profile.ci]`; see `docs/ci.md` for unverified action inputs |
| 2.3 Merge queue, nightly, ruleset | written | `merge-queue.yml`, `nightly.yml`, `.github/rulesets/main.json`; ruleset applied 2026-12-15; pull requests land through the queue ([#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39) covers the rest) |
| 2.4 Lock-diff rule, Renovate, release-please | written | `cargo xtask lock-diff` tested; Renovate is installed, its release-age rule is not yet seen at work ([#41](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/41)); release-please config unproven |
| 2.5 Move tally | out | Decision 29 |
| 2.6 `pages.yml` | written | Deploys the progress site with the tally reports; [#40](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/40) |
| 2.7 Self-hosted runners | out | Needs machines; open decision |
| 3.1 Issue types, forms, labels, Project | written | Forms and `.github/project.md` (steps for the owner); labels and issue types created 2026-12-15, the Project board: [#45](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/45) |
| 3.2 Claims | written | `claims.yml`, `.github/scripts/claims.js` (pure functions tested with node). `cargo xtask claim-scope` requires a linked, claimed Task on every pull request, except bots and small fixes with the label `no-task` (ADR 0024); the workflow step that reads the claim runs on pull requests; the race of two claims is unproven: [#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39). |
| 3.3 Digest, Coordination issues | written | `digest.yml`; the digest waits for its Discussion: [#44](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/44); Coordination issues are not opened yet |
| 4.1 `.agents/` skills, subagents, hooks | done locally | 24 skills, 6 subagents. Shims proven by piping events: a `.nif` write, an image, a write outside claimed paths, `git merge origin/main` and a stop without a hand-off note are refused. Not yet run inside a real agent tool: [#42](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/42). |
| 4.2 Profiles, MCP source, `agents sync` | done locally | Projections for Claude Code, Codex and Gemini CLI are written; their exact formats are unverified. `agents sync --check` validates the source. |
| 4.3 `dev setup` | done locally | Installs both git hooks into the repository's own hooks folder and chains to an existing hook. Proven: a staged `.esm` and a commit without a sign-off are refused. |
| 4.4 Plugin, agent workflows | written | Plugin files exist, format unverified. Agentic workflows for scout, reviewer and steward are not written: they need the published repository and model credentials. |
| 5.1 Local parallel development, rollout steps 0 to 4 | done in part | Bake-off recorded in `docs/parallel-development.md`: mbx is over 3 times faster on a second worktree once `build-dir` is removed (ADR 0023). Steps 0 to 3 done; step 4 (load control) waits for tests that need it. |
| 5.2 Remote cache, CI cache decision | out | Needs the bucket and runners |
| 6.1 `ports/sources.toml` | done | 27 sources with tier and licence; excluded paths and markers for the three mixed sources |
| 6.2 `xtask upstream` | done | `fetch`, `scan`, `diff`, `scan-diff`; tested on synthetic files and a local temporary repository. No real source fetched yet. |
| 6.3 Ledger tooling and hard limits | done in part | `ledger check`, `add`, `status`; marker scan of every change. Ported files are marked per file by a header and checked against the ledger (ADR 0025). Missing: re-scanning at the entry's commit (needs the cache in CI). |
| 6.4 Porter profile, skill, workflows | written | Profile, `port-from-upstream` skill and `imports.yml` (switched off by a variable). The porter workflow waits for publication. |
| 6.5 First two ports | out | Decision 29 |

## Beyond phases 0 to 6

Work done ahead of its phase, on the owner's request, all fresh code on synthetic data.

| Piece | Status | Evidence or what is missing |
| --- | --- | --- |
| Testing guide and gates | done | `docs/testing.md`; `cargo xtask lint` refuses a crate without a test, a parser without a fuzz folder, and a game-data test outside `tests/game_data*.rs` (ADR 0026) |
| Research method | done | `docs/research-method.md`, spec, observation and analysis-request templates (ADR 0027, 0040). `cargo xtask specs check` enforces the tags, sources, oracle class, the register and the no-code rule; `cargo xtask lint` runs it and also refuses a self-hosted runner in a pull request workflow (ADR 0041). No real spec exists yet. |
| Contract and data crates | done | `nvplay-contract` (plan, events, describe, SHA-256 digest, schema 2), `nvplay-install`, `nvdata-loadorder`, `nvdata-vfs`, testkits |
| Development lab | done in part | `nvdev-lab`, `lab` CLI, `nvdev-mcp` with four safe tools, `nvdev-systest`. `ProgramDriver` is unproven against a real engine binary. |
| Extension seams | done in part | `nvdata-script` catalogue with a required `source` per row, `nvsim-script` host trait and function table, `nvengine-extenders`, `nvengine-codemod` with a `ModRuntime` trait and a fake runtime, `nvengine-modsdk` with a WIT file; `docs/extension-points.md` and three skills. Every row and body is a synthetic example. Wasmtime and Luau are not added yet: their own `deps` change. `nvdata-resolve` is not written. |
| Decisions | done | Plan decisions 1 to 60; `docs/open-decisions.md` has no open row |

## Checks that wait for GitHub

The repository is published. A row stays until its issue closes; a part that is already shown says so.

| Check | From |
| --- | --- |
| The guard refuses the same test commit in CI | 0.2, [#38](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/38) |
| Every crate's tests pass on Linux and Windows (done: the merge queue runs them) | 1.3 |
| Every workflow runs green (`pr.yml`, `merge-queue.yml` and `pages.yml` do); action inputs listed as unverified in `docs/ci.md` | 2.1 to 2.6, [#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37) |
| The ruleset applies (done); a pull request lands through the merge queue (done) | 2.3, [#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39) |
| Two agents claim one Task and exactly one wins; expiry sweep releases a claim (done) | 3.2, [#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39) |
| Issue types and fields exist (done); the Project exists (`.github/project.md`) | 3.1, [#45](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/45) |
| Hooks refuse inside a real Claude Code session and one other agent CLI | 4.1, 4.2, [#42](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/42) |
| A pull request with a marker string fails CI | 6.3, [#38](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/38) |
