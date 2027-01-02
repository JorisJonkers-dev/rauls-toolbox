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
| 0.3 ADRs and open decisions | done | `docs/adr/0001` to `0033` and `0040` to `0063`; plan decisions 1 to 72. ADRs written since the publication are still numbered in sequence, although decision 35 names them by their Decision issue: none had one. What still waits for the owner is in `docs/open-decisions.md`. |
| 0.4 Freeze the old repository | dropped | Decision 60: no freeze |
| 1.1 Workspaces and folders | done | Root and `engine/` workspaces build; every top-level folder has a README. Bevy 0.20 without default features in the engine workspace. |
| 1.2 `areas.toml`, `xtask deps`, `lint`, `sync-workspace`, CODEOWNERS | done | All pass on the tree. Unit tests prove that a wrong family edge and a root crate resolving `bevy` are refused. `affected` walks reverse dependencies itself instead of using determinator; revisit if feature-level precision is needed. |
| 1.3 First crates | done | 12 crates at first, each with a README and passing tests, offline. The merge queue runs every test of both workspaces on Linux, macOS and Windows ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/51592697079)). |
| 1.4 Testkit generator and reader test | done | `nvdata-testkit` writes a plugin; `nvdata-esm` reads it |
| 1.5 `deny.toml`, `workspace-hack` | done | `cargo deny check` passes for both workspaces, with one ignored advisory and its reason in `deny.toml`; `cargo hakari verify` passes. `workspace-hack/` sits at the root, next to `xtask/`, and is listed beside the `crates/*` pattern. |
| 2.1 `pr.yml` | done in part | A claimed Task went through claim, pull request and green run ([#904](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/904) for [#903](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/903)). What is not shown is in the table "To prove on GitHub" of `docs/ci.md`: a run twice as fast, a commit with a trailer, a fork ([#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37)) |
| 2.2 CI caches and profile | done | `.github/actions/setup`, `.config/nextest.toml`, `[profile.ci]`; caches measured and action inputs checked, see `docs/ci.md` |
| 2.3 Merge queue, nightly, ruleset | done in part | `merge-queue.yml`, `nightly.yml`, `.github/rulesets/main.json`; ruleset applied 2026-12-15; pull requests land through the queue since that day ([first run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/49553010882)). The nightly run was green on 26 to 29 December 2026 and is red since 30 December only in the job "Fuzz the parsers"; a repair is on its way |
| 2.4 Lock-diff rule, Renovate, release-please | done in part | The lock-file rule refused [#923](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/923). Renovate has its dashboard ([#1](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/1)), reads the presets and holds young releases back there; it opened its first pull request on 2 January 2027 ([#950](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/950)), which carries the check `renovate/stability-days` and was refused for a missing sign-off, which `renovate.json` writes since. Its security exception is in `renovate.json` and is not seen yet, because there was no alert ([#41](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/41)). release-please was repaired in [#925](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/925) and opened the first release pull request, [#934](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/934); no release yet |
| 2.5 Move tally | done | `crates/tally`, the catalogues in `catalogue/`, ledger entries in `ports/ledger/tally/` |
| 2.6 `pages.yml` | done | Deploys [the site](https://jorisjonkers-dev.github.io/rauls-toolbox/) on every push to `main` and once a day, with one tally report per catalogue ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/51595554900); [#40](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/40)). The reports count tests as passing: the nightly runs of 26 to 29 December 2026 were green. |
| 2.7 Self-hosted runners | out | Needs machines; open decision |
| 3.1 Issue types, forms, labels, Project | written | Forms and `.github/project.md` (steps for the owner); labels and issue types created 2026-12-15, the Project board: [#45](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/45) |
| 3.2 Claims | written | `claims.yml`, `.github/scripts/claims.js` (pure functions tested with node). `cargo xtask claim-scope` requires a linked, claimed Task on every pull request, except bots and small fixes with the label `no-task` (ADR 0024); the workflow step that reads the claim runs on pull requests and has refused one whose Task had no claim ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/51402295484)). The sweep has released expired claims (on [#80](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/80) on 2026-12-22) and an agent's claim without a pull request ([#114](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/114)). Two claims at the same moment have not been tried: [#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39). |
| 3.3 Digest, Coordination issues | done in part | `digest.yml` finds its Discussion itself: started twice by hand on 2 January 2027, the first run opened [#952](https://github.com/JorisJonkers-dev/rauls-toolbox/discussions/952) and the second one wrote into the same one ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53268845809)); Coordination issues are not opened yet |
| 4.1 `.agents/` skills, subagents, hooks | done locally | 24 skills, 6 subagents. Each hook script was run with made-up events on 1 January 2027 and answered as `.agents/hooks/README.md` says; none refuses a push to `main` without a claim or reads a trailer, and an event that is not JSON ends with status 1, not 2. In Claude Code `guard-git` refuses `git merge origin/main`; an edit outside its clone passes. The refusal of an edit was shown on 2 January 2027 in a real session of Claude Code: `guard-write` refused an edit of a file under `docs/` in a worktree without a claim, with status 2 and the reason, before anything was written. For Vibe only the git hooks act: `commit-msg` refuses a commit without a sign-off there: [#42](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/42). |
| 4.2 Profiles, MCP source, `agents sync` | done locally | Projections for Claude Code, Codex and Gemini CLI are written; their exact formats are unverified. Only the one for Claude Code wires hooks; those for Codex and Gemini CLI name MCP servers (and for Gemini CLI the instructions). `agents sync` writes no file for Vibe, so for Vibe only the git hooks act. `agents sync --check` validates the source. |
| 4.3 `dev setup` | done locally | Installs the git hooks `pre-commit`, `commit-msg` and `pre-push` into the repository's own hooks folder and chains to an existing hook. Proven: a staged `.esm` and a commit without a sign-off are refused. |
| 4.4 Plugin, agent workflows | written | Plugin files exist, format unverified. Agentic workflows for scout, reviewer and steward are not written: they need model credentials. |
| 5.1 Local parallel development, rollout steps 0 to 4 | done in part | Bake-off recorded in `docs/parallel-development.md`: mbx is over 3 times faster on a second worktree once `build-dir` is removed (ADR 0023). Steps 0 to 3 done; step 4 (load control) waits for tests that need it. |
| 5.2 Remote cache, CI cache decision | out | Needs the bucket and runners |
| 6.1 `ports/sources.toml` | done | Every source with its tier and licence (41 now); excluded paths and markers for the mixed ones |
| 6.2 `xtask upstream` | done | `fetch`, `scan`, `diff`, `scan-diff`; tested on synthetic files and a local temporary repository. Each ledger entry of step 6.5 records its scan result. |
| 6.3 Ledger tooling and hard limits | done in part | `ledger check`, `add`, `status`; marker scan of every change. Ported files are marked per file by a header and checked against the ledger (ADR 0025). Missing: re-scanning at the entry's commit (needs the cache in CI). |
| 6.4 Porter profile, skill, workflows | written | Profile, `port-from-upstream` skill and `imports.yml` (switched off by a variable). The porter workflow is not written. |
| 6.5 First two ports | done in part | Four pieces of NVForever and one of NVRE are ported, next to the seeds of the owner's repositories (`ports/ledger/`). No piece of nv-rs is. |

## Beyond phases 0 to 6

Work done ahead of its phase, on the owner's request, all fresh code on synthetic data.

| Piece | Status | Evidence or what is missing |
| --- | --- | --- |
| Testing guide and gates | done | `docs/testing.md`; `cargo xtask lint` refuses a crate without a test, a parser without a fuzz folder, and a game-data test outside `tests/game_data*.rs` (ADR 0026) |
| Research method | done | `docs/research-method.md`, spec, observation and analysis-request templates (ADR 0027, 0040). `cargo xtask specs check` enforces the tags, sources, oracle class, the register and the no-code rule; `cargo xtask lint` runs it and also refuses a self-hosted runner in a pull request workflow (ADR 0041). Specs exist for the file formats, scripts, extenders and more (`specs/`); some observations are done, and those that need the running game are open. |
| Contract and data crates | done | `nvplay-contract` (plan, events, describe, SHA-256 digest, schema 2), `nvplay-install`, `nvdata-loadorder`, `nvdata-vfs`, testkits |
| Development lab | done in part | `nvdev-lab`, with four safe requests as `cargo xtask lab` and `raul mcp --tools lab`; `nvdev-systest`. `ProgramDriver` is unproven against a real engine binary. |
| Extension seams | done in part | `nvdata-script` catalogue with a required `source` per row, `nvsim-script` host trait and function table, `nvengine-extenders`, `nvengine-modsdk` with a WIT file, and `nvengine-codemod`, which runs code mods in the engine behind the trait `ModRuntime`; `docs/extension-points.md` and three skills. Missing: Luau, which comes with a change of its own (D3 in `docs/design/README.md`). |

## Checks that wait for GitHub

What is not shown yet. A row goes when a run shows it.

| Check | From |
| --- | --- |
| The guard refuses the same test commit in CI | 0.2, [#38](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/38) |
| Two workflows have no green run: `imports.yml` (switched off) and `release-labels.yml` (never started). `release.yml` is green in its new form ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53218873751)) | 2.1 to 2.6, [#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37) |
| Two agents claim one Task at the same moment and exactly one wins | 3.2, [#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39) |
| The Project exists with its fields (`.github/project.md`) | 3.1, [#45](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/45) |
| A pull request of Renovate lands with its own sign-off, and a security one comes without waiting for the seven days | 2.4, [#41](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/41) |
| A pull request with a marker string fails CI | 6.3, [#38](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/38) |
