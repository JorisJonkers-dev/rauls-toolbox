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
cargo xtask claim duplicates list live claims   # is there an issue for this already?
cargo xtask claim overlap 12 15             # can these two Tasks be done at the same time, next to all others?
cargo xtask claim overlap 12 --with docs/a.md crates/b/   # may Task 12 take these paths too?
```

| Command | Checks |
| --- | --- |
| `guard [--staged / --base <rev> / --commit-msg <file>]` | Refuses game file extensions (plugins, archives, meshes, textures, audio, movies, saves, executables and libraries) by name and by content, images off the allow-list, oversized files, large unmarked YAML in the loot folders, and a commit without `Signed-off-by` |
| `lint` | Areas, SPDX header on source files, file size (a warning over 800 lines, a failure over 1,500, test code not counted), banned central files, crate folders and names, a README per crate, `forbid(unsafe_code)` or a reason, the process ban, dated retries, a reason on every `#[ignore]`, `Port of` marks, no quoted documentation in comments, and the specs check |
| `deps` | The dependency rules between crate families; Bevy only in the engine |
| `sync-workspace --check` | The two workspaces agree on shared settings and every crate inherits `version`, `edition`, `rust-version` and, with exceptions, `license` |
| `areas --base <rev> [--one] [--cross-cutting]` | Prints the areas of `areas.toml` the change touches; `--one` fails on more than one |
| `affected --base <rev> [--github-output]` | Which crates a change can affect, as nextest filtersets and job flags |
| `title "<title>"` | A conventional commit title; a `feat`, `fix`, `perf`, `refactor` or `test` title must name a crate or an area |
| `lock-diff --base <rev> [--deps-label]` | Lock files change only in a dependency change: with a manifest of their workspace, or under the label `deps` |
| `claim <issue> [--agent <id>] [--type <type>] [--name <name>] [--base <rev>] [--worktrees <folder>]` | Not a check: posts `/claim` for the Task, waits for the bot's answer, and on a thumbs up makes the worktree with its claim file (Paths read from the issue). On a refusal it prints the bot's reason and exits non-zero |
| `claim list` | Not a check: the live claims with Task, branch, holder, end and Paths |
| `claim overlap <issue>… [--with <path>…]` | The Paths of the named Tasks meet neither each other, nor those of a live claim, nor the files of an open pull request. Names each pair with the paths that meet, and exits 1 |
| `claim duplicates <words>` | Not a check: the open issues whose title holds at least half of the words, the best first |
| `claim-scope` | A pull request links a Task its author has claimed, is the dependency bot's, or is a small `no-task` fix |
| `release-pull-request --base <rev> --author <login> --head-ref <branch> --base-ref <branch> --head-repo <repo> --repo <repo>` | Not a check: prints `true` for the [release pull request](releases.md), for which CI leaves out `areas` and `claim-scope` |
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
- `claim` and `agent new` make the worktree outside the repository, next to the clone: a clone at `~/Projects/<owner>/<repo>`
  gets it at `~/Projects/<owner>/worktrees/<repo>/<name>`. `--worktrees <folder>` names another folder; one inside the
  repository or inside another worktree is refused, and so is a name that another worktree of the clone has.
- `agent list` shows every worktree of the clone with its branch and its folder, also one at the old place
  `.claude/worktrees/` or one that git made by hand. `agent rm <name>` removes any of them; when two have the same name it
  asks for the folder. It never removes the main checkout, and it refuses a worktree with changes unless you add `--force`.
- No work without a live claim: the agent write hook refuses an edit in a worktree with neither a claim file nor the
  `no-task` mark, whichever folder the session runs in; the git `pre-commit` hook refuses a commit on a branch other
  than the claim's, and one with a file outside the Paths of the claim, also when a shell command wrote it; the git
  `pre-push` hook asks GitHub with `gh` whether the claim is live and refuses the push when it is not, or when GitHub
  cannot be reached. Only the owner sets `RAUL_ALLOW_OFFLINE_PUSH=1` to push without the network check.
- The claim bot refuses a claim whose Paths overlap those of another live claim and names that issue.
- `claim list`, `claim overlap` and `claim duplicates` ask GitHub with `gh` and only read. `claim overlap` follows the
  rule of the bot. A test of `xtask` asks both about the same Tasks; that test needs `node`. A Task is not compared with
  its own claim, nor with its own pull request: one with a branch `<type>/<number>-<slug>` of the Task, or whose text
  says that it fixes the Task. A note names the claim or the pull request that was left out for this.
- A closed Task holds nothing, whatever its label says; `claim overlap` refuses one that you name. A claim past its end
  counts until the bot gives it free at its hourly sweep, as it does for the bot.
- `claim overlap <issue> --with <path>…` adds paths to those of one Task before they are compared. Ask this before you
  change a claimed Task.
- `claim duplicates` leaves out words such as `the`, and a word of four letters or more also finds a longer form.
- The lock file of a workspace needs no line in the Paths of a Task that can change a manifest of the same workspace or of
  the root workspace, and does not keep two such Tasks apart. That holds for the engine, Raul's window and the fuzz workspaces. When a changed manifest explains the lock file, `claim-scope`, `areas` and the
  `pre-commit` hook leave it out.
- To widen the Paths of a claimed Task: edit the Task, comment `/release`, wait for the bot's answer, comment `/claim`
  again with the same branch, and change `paths` in `.claim.json`. The bot refuses a second `/claim` while the first is live.

## What `lint` reads

A rule about shipped code does not read test code. Test code is a file in a `tests/` folder, a file named `tests.rs` or
`*_tests.rs`, the file of a module under `#[cfg(test)]`, and any item under `#[cfg(test)]` in another file. The code after
such an item is read. Rules about the repository as a whole, and rules about where text and code come from, read every file.

| Rule | Reads test code | Why |
| --- | --- | --- |
| File size | No | A long test module does not make the shipped code harder to change |
| Input and output only in edge files (roles) | No | A test may read files |
| Process ban | No | A test may start a program |
| `RawFormId` and 32-bit form ids | No | A test may build the narrow id that the shipped code refuses |
| Areas, banned names | Yes | Every tracked file has one place |
| SPDX header | Yes | Every source file has a licence |
| Quoted documentation in comments | Yes | The licence of the text holds in a test too: [ADR 0048](../adr/0048-third-party-code.md), decision 7 |
| `Port of` marks, `source:` comments of lodwright | Yes | They say where code and facts come from |
| A test per crate, game-data tests, a reason on `#[ignore]` | Yes | They are about tests |
| Crate folders, README, `forbid(unsafe_code)`, fuzz targets, script catalogue, workflows, specs, dated retries | Not Rust test code | They read manifests, crate roots and other files |

## Limits and known faults

- `lint` finds test code in the text, not with a parser. A test attribute on a field, a variant or a statement, or one
  that a macro writes, is read as shipped code.
- In a merge commit, the `pre-commit` hook compares only the files that differ from both sides with the Paths; `claim-scope`
  in CI compares the whole pull request.
- The `pre-push` check needs `gh` signed in; a worktree with no `.claim.json` is not checked.
- `claim overlap` compares the part of a glob before its first wildcard, as the bot does. It can name two Tasks that no
  real file brings together. It misses none, except for the lock files and the list of the feature pages: like the bot
  it leaves them out for a Task or a pull request that also has a manifest or a page. A line in the Paths of a Task that
  is a sentence and no path is compared as if it were a path, so it meets nothing.
- GitHub lists at most 3,000 files of a pull request. `claim overlap` says so when a pull request reaches that.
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
  `fuzz`, `dev`, `agent`, `claim`, `check`). Command table: [AGENTS.md](../../AGENTS.md). Where each check runs in CI:
  [docs/ci.md](../ci.md) and `.github/workflows/pr.yml`. The rules behind them: [LEGAL.md](../../LEGAL.md),
  [docs/architecture.md](../architecture.md), [docs/testing.md](../testing.md).
- Tests: unit tests in each module of `xtask`.
