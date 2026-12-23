# Contributor checks

Summary: the `cargo xtask` commands that check a change to this repository before and in a pull request.

`cargo xtask` is the one place where every check of the repository lives, so that a developer, a git hook and CI run the
same code. This page covers the checks of a change: set up a clone, check one component or only what a change touches,
and the rules a pull request meets (game data, file and crate rules, dependency rules, one area, title, lock files).
Other tasks have their own pages: [upstream scan](upstream-scan.md), [ledger](ledger.md),
[feature catalogues](feature-catalogues.md), [synthetic worlds](synthetic-worlds.md), [real-file lane](game-data-lane.md).

## State

Built. Every command below runs and has unit tests in `xtask`.

## How to use it

```sh
cargo xtask dev setup                       # tools, git hooks (pre-commit, commit-msg), agent projections
cargo xtask check                           # no name: list the components and their crates
cargo xtask check nvmod --only test         # one component; steps: fmt, clippy, test, rules
cargo xtask check --changed --base main     # exactly the crates a change affects, in the right workspace
cargo xtask guard --base main               # game data, images, file size, sign-off since main
cargo xtask lint && cargo xtask deps && cargo xtask sync-workspace --check
cargo xtask areas --base main --one         # the change stays inside one area
cargo xtask title "fix(nvmod-deploy): keep the old tree on a failed step"
```

| Command | Checks |
| --- | --- |
| `guard [--staged / --base <rev> / --commit-msg <file>]` | Refuses game file extensions (plugins, archives, meshes, textures, audio, movies, saves, executables and libraries) by name and by content, images off the allow-list, oversized files, large unmarked YAML in the loot folders, and a commit without `Signed-off-by` |
| `lint` | Areas, SPDX header on source files, file size (a warning from 800 lines, a failure over 1,500), banned central files, crate folders and names, a README per crate, `forbid(unsafe_code)` or a reason, the process ban, dated retries, a reason on every `#[ignore]`, `Port of` marks, no quoted documentation in comments, and the specs check |
| `deps` | The dependency rules between crate families; Bevy only in the engine |
| `sync-workspace --check` | The two workspaces agree on shared settings and every crate inherits `version`, `edition`, `rust-version` and, with exceptions, `license` |
| `areas --base <rev> [--one] [--cross-cutting]` | Prints the areas of `areas.toml` the change touches; `--one` fails on more than one |
| `affected --base <rev> [--github-output]` | Which crates a change can affect, as nextest filtersets and job flags |
| `title "<title>"` | A conventional commit title; a `feat`, `fix`, `perf`, `refactor` or `test` title must name a crate or an area |
| `lock-diff --base <rev> [--deps-label]` | Lock files change only in a dependency change |
| `claim <issue> [--agent <id>] [--type <type>] [--name <name>] [--base <rev>]` | Not a check: posts `/claim` for the Task, waits for the bot's answer, and on a thumbs up makes the worktree with its claim file (Paths read from the issue). On a refusal it prints the bot's reason and exits non-zero |
| `claim-scope` | A pull request links a Task its author has claimed, or is a small `no-task` fix |
| `bench [--quick] [--mods N] [--files N] [--paths N] [--iterations N]` | Not a check: times the conflict view and the staging plan on a large synthetic mod set (default 100 mods of 2,000 files over 20,000 paths) in a release build, and prints the median of each in milliseconds. The world is made by code (`crates/nvdev-systest/examples/bench`) in the temporary folder; no game file is used. Numbers compare only on one machine; nothing is tuned yet |
| `fuzz check` / `fuzz replay` | Every fuzz target compiles; every committed seed runs through its target and a panic fails |
| `features [--check]` | The [feature page](README.md) index is current and every page has its title and summary |
| `codeowners [--check]` | Writes or checks `.github/CODEOWNERS` from `areas.toml` |
| `catalogue check [--base <rev>]` / `catalogue prepare` | `tally check` on every feature catalogue, in process; `prepare` writes the files the catalogues read |
| `tally <command>` | Any command of the catalogue tool (`check`, `report`, `refs`, `ingest`, `ids`, `doc`), run in process; its exit codes are 0 ok, 1 findings, 2 error or usage ([feature page](feature-catalogues.md)) |
| `agents sync [--check]` | Writes or checks the per-tool projections of `.agents/` |

## What happens

- Every command exits 0 when it passes and non-zero with a message that names the file and the rule when it fails.
- `check <component>` runs format, Clippy with warnings as errors, nextest and the repository rules for the crates whose
  package name starts with the component. An unknown name lists the components. `engine` selects every crate of the
  engine workspace. Words after `--` go to nextest.
- `check --changed` takes the crates from `affected` for the working tree (committed, staged, unstaged and new files) and
  does nothing when none is affected. Some paths (such as `.github/` and `xtask/`) affect everything, and some affect nothing.
- `dev setup` installs the pinned tools through `mise`, the three git hooks (`pre-commit`, `commit-msg`, `pre-push`) and the projections. A hook of your own is kept
  as `<name>.local` and runs first. `dev` has no other command.
- `areas` fails a change in two areas unless it carries the label `cross-cutting`.
- `fuzz replay` needs neither `cargo-fuzz` nor a nightly toolchain.
- The `agent` commands (`new`, `list`, `rm`, `doctor`, `handoff`) make and remove a worktree with its own branch, build
  output and, for a claimed Task, its claim file; `new` names the branch `task/<issue>-<name>` with a claim. `new`
  needs `--issue` with `--paths`, or `--no-task` for a fix of at most 25 lines in one area with no new file.
- No work without a live claim: the agent write hook refuses an edit in a worktree with neither a claim file nor the
  `no-task` mark; the git `pre-commit` hook refuses a commit on a branch other than the claim's; the git `pre-push`
  hook asks GitHub with `gh` whether the claim is live and refuses the push when it is not, or when GitHub cannot be
  reached. Only the owner sets `RAUL_ALLOW_OFFLINE_PUSH=1` to push without the network check.
- The claim bot refuses a claim whose Paths overlap those of another live claim and names that issue.

## Limits and known faults

- The `pre-push` check needs `gh` signed in; a worktree with no `.claim.json` is not checked.
- Two overlapping Tasks claimed within the same seconds can both be accepted: the claim bot handles one request at a time
  per issue, not per repository.
- The `no-task` mark is checked by the write hook only as present or absent; the 25-line, one-area and no-new-file limits
  are enforced by `claim-scope` in CI.
- `guard` and `lint` read tracked files, so a file you have not added is not seen until it is staged.
- `lint` only warns about a crate marked `seeded` and about Rust files over 800 lines.
- The checks see files, not meaning: they cannot tell that a name is a real game asset.
- `affected` marks every crate when a file under `.github/`, `.cargo/`, `.config/`, `xtask/`, `Cargo.toml`,
  `rust-toolchain.toml` or `mise.toml` changes.

## Where it lives

- Crate: [`xtask`](../../xtask/) (one module per command: `guard`, `lint`, `deps`, `areas`, `affected`, `pull_request`,
  `fuzz`, `dev`, `agent`, `check`). Command table: [AGENTS.md](../../AGENTS.md). Where each check runs in CI:
  [docs/ci.md](../ci.md) and `.github/workflows/pr.yml`. The rules behind them: [LEGAL.md](../../LEGAL.md),
  [docs/architecture.md](../architecture.md), [docs/testing.md](../testing.md).
- Tests: unit tests in each module of `xtask`.
