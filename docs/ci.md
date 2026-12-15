# CI

How the workflows in `.github/` fit together, and what is still unproven. The design and its
reasons are in section 11 of [PLAN.md](PLAN.md).

> **Nothing here has run on GitHub.** The repository is local and unpublished (decision 29).
> The workflow files pass `actionlint` and nothing more. Every row under
> [To prove on GitHub](#to-prove-on-github) is open until a run shows it.

## Workflows

| File | Runs on | Does |
| --- | --- | --- |
| `workflows/pr.yml` | Every pull request | Plans what the change affects, runs the guards, then formats, lints and tests only the affected crates |
| `workflows/merge-queue.yml` | The merge queue | Both workspaces in full on Linux; on macOS and Windows, clippy and tests of the platform-sensitive crates only ([below](#platform-sensitive-crates)) |
| `workflows/nightly.yml` | Nightly, or by hand | Every crate's tests on three platforms, fuzzing, mutation testing, unused dependencies. The net under the platform rule |
| `workflows/advisories.yml` | Daily, or by hand | `cargo deny check advisories` on both lock files; its own workflow so that a new advisory does not hold back the Pages deploy |
| `workflows/pages.yml` | A push to `main`, daily at 05:17 UTC, or by hand | Renders the tally reports from the results of the latest green nightly run (looked up with `gh run list`; none yet means the reports show nothing as passing) and deploys the progress site. It no longer uses `workflow_run`, which zizmor refuses. |
| `workflows/release.yml` | Weekly, or by hand | Opens one combined release pull request |
| `actions/setup` | Used by the others | Pinned tools, the compiler cache and the Cargo cache |
| `rulesets/main.json` | Applied by hand after publication | The rules for `main` |

`claims.yml` answers `/claim`, `/release` and `/handoff` on issues. Its `issue_comment` trigger is the one entry in `.github/zizmor.yml` (owner's decision, 2026-12-14): the job acts only for the author associations OWNER, MEMBER and COLLABORATOR (checked in the job condition and again in `.github/scripts/claims.js`), checks out the default branch and nothing from the event, has only the permissions it uses, and puts no comment text in a `run:`.

Other workflows in the folder (digest, imports) belong to phases 3 and 6 and are
described with them.

## The pull request run

1. **Plan.** `cargo xtask affected --base <rev> --github-output` compares the pull request with
   its base and writes job flags: `rust`, `root`, `engine`, `root_filter`, `engine_filter`,
   `root_os_filter`, `engine_os_filter`, `all_os`, `deny` and `fuzz`. The two `*_os_filter`
   values are the nextest filtersets of the affected platform-sensitive crates per workspace;
   `all_os` is true when either is set.
2. **Guard.** Always runs. It holds every check that protects the rules: game data and images,
   the sign-off, the upstream scan of the diff, the ledger, naming and file rules, the family
   dependency rules, the two workspaces staying in step, CODEOWNERS, the feature page index, the agent projections, the
   lock-file rule, the one-area rule and the title.
3. **Format, Clippy and tests.** Only when `rust` is true, and per workspace only when that
   workspace is affected. Tests run through nextest with the filterset from the plan.
4. **macOS and Windows.** Only when the pull request carries the label `all-os`; the job then
   runs nextest on every affected crate of its workspace. Without the label a pull request is
   tested on Linux only, and the merge queue is where the other two systems run.
5. **Fuzz targets.** Only when `fuzz` is true: a file under `fuzz/` or `crates/<package>/fuzz/`
   changed, or a crate that a fuzz workspace depends on is affected. `cargo xtask fuzz check`
   runs `cargo check --locked` over every fuzz workspace with the pinned toolchain and names the
   workspace and target that fails. `cargo xtask fuzz replay` then builds each target as its
   libFuzzer binary and runs every committed seed (`<fuzz workspace>/seeds/<target>/`) through it
   once; a panic or a failed assertion fails the job and names the target and the seed. Neither
   needs `cargo-fuzz` or nightly. A target with no seed fails the replay.
6. **Licences and advisories.** Only when a manifest or a lock file changed.
7. **Workflow security and secrets.** Always. `actionlint` and `zizmor --offline` (configuration
   `.github/zizmor.yml`) read the workflow files; `gitleaks git` (configuration `.gitleaks.toml`)
   scans the commits of the pull request. Both tools are pinned in `mise.toml`. Neither takes a
   secret or a permission beyond `contents: read`.
8. **Pipeline Complete.** Fails when any job failed or was cancelled. A skipped job passes: the
   plan decided the change cannot affect it. This is the only required check, so the list of
   required checks never needs editing when a job is added.

A pull request that changes only documents runs Plan, Guard and Pipeline Complete, and no Rust
job.

The pull request title and labels are untrusted text. They reach the scripts through
environment variables and are never written into a script by `${{ }}`.

## Platform-sensitive crates

`cargo xtask affected --platforms` decides which crates run their tests on macOS and Windows.
The decision is read from the sources, so it cannot go stale: `xtask/src/affected.rs` (`sensitive`)
and `xtask/src/roles.rs` (`platform_marks`, `is_system_package`). Run `cargo xtask affected --platforms`
for the list with the reason for each sensitive crate; `--json` for a machine-readable form; and
`--platforms --workspace root|engine --github-output` writes `platform_filter`, `platform_packages`
and `platform_count` for one workspace, which the merge queue reads.

A crate is **platform-agnostic** only when every one of these holds. Otherwise it is
**platform-sensitive**, and the reason is printed:

1. Its role is `domain` or `contract`, and it names no edge file.
2. No `.rs` file under its `src/`, `tests/` or `benches/` shows, outside a comment line, a whole
   token of `std::path`, `Path`, `PathBuf`, `OsStr`, `OsString`, `std::os`, `std::env`,
   `target_os`, `target_family`, or any input and output mark of the purity rule (`std::fs`,
   `std::net`, `std::process`, `SystemTime::now`, `Instant::now`, `File::open`, `Command::new`
   and the rest of `IO_MARKS`). A line with `cfg` that names `windows`, `unix` or a `target_*`
   setting counts too. The whole file is read, test modules included.
3. It has no build script (`build.rs`, a `build` key, or a `links` key).
4. It depends, in `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`, on no package
   outside the workspace that binds a system or builds native code: the packages of
   `OUTSIDE` (`tokio`, `clap`, `bevy`, `winit` …) and of `SYSTEM` (`libc`, `windows-sys`,
   `tempfile`, `dirs`, `sysinfo`, `rusqlite` through `OUTSIDE` …), and any name ending in `-sys`.
5. Every workspace crate it depends on, in any table, is platform-agnostic too. This is
   repeated until nothing changes, so sensitivity reaches the dependents.

Two choices the rule leaves open, and what they do:

- Rule 4 looks at the packages a crate names itself, not at what those packages pull in.
  `cargo metadata` would give the whole graph, but the xtask does not read it. A crate that
  reaches `libc` only through a dependency of a dependency is agnostic here; nightly is the net.
- A workspace member whose manifest cannot be read is `seeded` and therefore sensitive. The
  `workspace-hack` crate holds no code and is left out of both lists.

### What the rule finds today

Counted on 2026-12-15 from the tree of this change. Tests are counted with
`cargo nextest list --workspace --tests` (default profile, one line per test; ignored tests are
listed too) and grouped by the package in front of `::` in each line.

| Workspace | Platform-sensitive | Platform-agnostic | Tests sensitive | Tests agnostic |
| --- | --- | --- | --- | --- |
| root | 88 | 6 | 7267 of 7313 | 46 |
| engine | 5 | 1 | 31 of 33 | 2 |
| both | 93 | 7 | 7298 of 7346 (99.3 %) | 48 (0.7 %) |

The agnostic crates are `nvbase-digest`, `nvbase-jobs`, `nvbase-schema`, `nvdev-testctl-proto`,
`nvplay-ownership` and `ttwright-contract` (root) and `nvengine-modsdk` (engine). Most sensitive
crates are sensitive for their role alone: every `service`, `app`, `adapter`, `driver`,
`support`, `testkit` and `seeded` crate is, and so is a `domain` or `contract` crate whose tests
use `std::fs` or `Instant::now`. The macOS and Windows jobs therefore run almost the whole test
suite for almost any change. The rule does what the issue states; narrowing it (for example,
treating a service without an edge as agnostic, or a test that only reads a file as agnostic)
is a decision for the owner, not for this rule.

The crates that failed on Windows in pull request #98 (`nvbase-files`, `nvmod-saves`,
`nvmod-deploy`, `raul-jobs`, `raul-cli`, `ttwright-store`, `nvdev-systest`, `xtask`) are all
sensitive. Of the crates on the old hand-written list, none is agnostic now (`nvbase-paths`,
`nvbase-process` and `nvplay-install` are sensitive; the prefixes `raul-store-`, `raul-gui`,
`nvengine-render`, `nvengine-audio` and `nvengine-input` match no crate today), so no mark had to
be widened for an old entry.

### The merge queue

`merge-queue.yml` runs every job on the required check, so no job is skipped. On Linux both
workspaces run clippy and nextest in full, as before. On macOS and Windows the `test` job
reads the platform split of its workspace: clippy runs with `-p` for each sensitive crate, and
nextest runs with the sensitive filterset. A workspace with no sensitive crate prints a notice
and its steps are skipped inside the job, which still succeeds.

### Pull requests

`pr.yml` runs the macOS and Windows jobs only when the label `all-os` is set, on every affected
crate. The rule is not the trigger: 93 of 100 crates are sensitive, so it would start both systems
on nearly every pull request. The cost is that a failure only macOS or Windows shows is first seen
in the merge queue; set the label on a change that is likely to behave differently there. The
plan still writes the `*_os_filter` outputs, and `cargo xtask affected --platforms` reports the
rule's answer.

### Nightly is the net

`nightly.yml` runs every crate's tests on all three systems, without the rule. It is the check
that the rule has no hole. When nightly fails on macOS or Windows in a crate the rule calls
agnostic, the rule has a hole: do not skip the crate. Find the construct the rule missed (the
platform-specific path, the system type, the native dependency reached through a package the
rule does not name), add its mark or its package to `roles.rs` with a unit test in the same
change, and check that the crate is now sensitive with `cargo xtask affected --platforms`.

## Running the pull request jobs locally with act

`act` 0.2.8x and Docker ran the jobs of `pr.yml` on 2026-12-14, with no token and no secret. Method: a
`pull_request` event file with the base and head commits, `act pull_request -W .github/workflows/pr.yml -j <job>
-e <event.json> -P ubuntu-latest=<image> --pull=false`, started from a plain clone of the branch (a git worktree has a
`.git` file that points outside the container). The images were `catthehacker/ubuntu:act-latest` for jobs that need
no Rust and `catthehacker/ubuntu:rust-latest` for the others; the first pull of an image and of each action is the
only network use. act ran on arm64; `--container-architecture linux/amd64` was not needed.

| Job | State under act (second run, after the setup action runs uncached without the cache service) |
| --- | --- |
| Plan | Passes. |
| Guard | Every step passes except the two that judge the pull request itself, which correctly refuse the event: "one area" (this branch spans nine areas; passes with the label `cross-cutting` in the event) and "links a claimed Task" (needs a `Fixes #n` and the GitHub API). |
| Format | Passes. |
| Clippy and tests (root, Linux) | Clippy (2 min) and 5628 tests (2.5 min) pass uncached on arm64. The job fails only at "Upload test results": `actions/upload-artifact` needs `ACTIONS_RUNTIME_TOKEN`, which act does not set unless started with `--artifact-server-path`. Act only; the workflow is right. |
| Clippy and tests (engine, Linux) | The same: Clippy (1 min) and 33 tests pass, then the artifact upload fails for the same reason. |
| Tests (macOS, Windows) | Cannot run: act has no macOS or Windows runner. |
| Fuzz targets | Passes (`fuzz check` and `fuzz replay`). |
| Licences and advisories | Passes. |
| Workflow security | Passes `actionlint` and `zizmor --offline`: no error, one approved ignore (`issue_comment` in `claims.yml`). zizmor 1.33.1 still exits 12 for its 11 low-severity `self-repository` hints (`uses: ./.github/actions/setup`); the suggested `$/` spelling is rejected by actionlint 1.7.12, and `--min-severity medium` was not approved, so this is open for the owner. |
| Secret scan | Passes, but scans 0 commits: the copy of the work folder act mounts has no commits between `BASE` and `HEAD`. Run `gitleaks git` by hand for a real result. |
| Catalogue ids | Passes. |
| Pipeline Complete | Not run: it needs every job above, and the matrix jobs fail in act at the artifact upload. |

The same commands run without act are the "done when" list of the end-to-end task: `cargo xtask lint`, `deps`,
`guard`, `catalogue check`, `fuzz check` and the rest of the Guard job, `cargo deny check`, `actionlint` and `zizmor`.

## Rules the workflows keep

- **Least privilege.** Every workflow starts from `contents: read`. Only the release job
  (opening a pull request) and the Pages deploy job get more.
- **`pull_request`, never `pull_request_target`**, for every job that runs code from the
  change.
- **One run per pull request.** A new push cancels the run before it.
- **No bot pushes to `main`.** release-please and Renovate open pull requests that go through
  the queue. Nothing commits reports or pictures.
- **Numbers only.** CI uploads JUnit files and nothing made from game data: no frames, no
  images, no recordings (copyright rule 1).
- **No lane without a runner.** Test levels T3 and T4 need self-hosted runners. None is
  registered, so those jobs are comments in `nightly.yml` and are not scheduled.
- **No attribution check.** The guard checks the sign-off only.
- **Actions are pinned to a commit.** Each `uses:` names a full commit hash with the version in
  a comment. Renovate moves them.

## A security fix inside the cooldown

Decision 34 holds back every crate version younger than seven days, in Cargo
(`.cargo/config.toml`, `global-min-publish-age`) and in Renovate (`minimumReleaseAge`). A fix
for a published advisory is the one exception: it may be taken on the day it is released.

**Renovate.** `vulnerabilityAlerts` in `renovate.json` clears the release age, the schedule and
the group for security pull requests, and labels them `deps` and `security`. It needs the
dependency graph and Dependabot alerts switched on for the repository.
`osvVulnerabilityAlerts` adds advisories from the OSV database for direct dependencies; Renovate
marks that option experimental.

**By hand**, when `cargo deny check advisories` names an advisory whose fixed version is
younger than seven days:

1. Confirm the advisory id and the fixed version on the advisory's own page.
2. In its own change, labelled `deps` and `security`, update only that crate, with the cooldown
   switched off for that one command:

   ```
   cargo update -p <crate> --precise <fixed version> \
     --config 'registry.global-min-publish-age="0 days"'
   ```

   Run it in the root, in `engine/` and in every folder with its own lock file that holds the
   crate (`git ls-files '*Cargo.lock'`).
3. Check that the lock diff holds that crate and nothing else, and that
   `cargo deny check advisories` passes without an `ignore` entry for the advisory.
4. Name the advisory id and the fixed version in the commit message.

The override is never written into `.cargo/config.toml` and never used for anything but a
named advisory. An advisory is not ignored in `deny.toml` on the ground that its fix is inside
the cooldown; an `ignore` entry is for an advisory without a fix, with the reason and the way
out written beside it.

## Caches

- **Compiler cache:** sccache as `RUSTC_WRAPPER`, backed by the GitHub Actions cache.
- **Cargo cache:** `Swatinem/rust-cache`, keyed per job and workspace, saved only from `main`
  and the merge queue so that pull requests cannot fill it with one-off entries.
  - **Checked on 2026-12-15 (no run yet on GitHub).** rust-cache puts the GitHub job id into
    its key by default (`add-job-id-key`, README), so a cache is shared only by jobs with the
    same id, the same `cache-key` input and the same runner. The jobs that share the key
    `root` and `engine` are `check` and `check-os` in `pr.yml`, `test` in `merge-queue.yml` and
    `test` in `nightly.yml`. Pull requests read the caches of `main` only, and `main` runs
    `nightly.yml`, which saves under job `test`. So the merge queue's `test` job can restore
    the cache that nightly saves on `main`, but not the one `check` would use: the two never
    meet. Nothing on `main` saves under `check`, so pull requests restore nothing from the Cargo
    cache and rely on sccache alone.
  - **Merge-queue saves are wasted.** `save-if` in `actions/setup` is true for `merge_group`.
    A queue run's ref is `refs/heads/gh-readonly-queue/...`, which the next queue run does not
    read (it reads `main` and its own ref only), so that save feeds nothing. Fix in
    `actions/setup/action.yml`, which this Task does not own: save only when
    `github.ref == 'refs/heads/main'`. Whether `check` should share one cache with nightly is a
    separate question, answered by the same job-id setting and not changed here.
  - The merge queue's key is not changed in this Task: the key is already the same as the one
    `pr.yml` and `nightly.yml` use, and the mismatch is in the job id and in the setup action.
- The local build cache (mr-boxington) is not installed in CI. Whether its action replaces
  sccache and rust-cache is step 6 of the rollout in section 12.6 of the plan. Never save the
  same data with two actions.

The rule in `AGENTS.md` against setting `RUSTC_WRAPPER` is about a developer's shell, where it
would switch the local cache off. CI sets it on purpose.

## Tests that need game data

`.config/nextest.toml` serves both workspaces; the engine workspace is run with
`--config-file ../.config/nextest.toml`.

Every profile has a `slow-timeout`: a test is reported as slow after 60 s and terminated after
three such periods (180 s). One test, `two_thousand_archives_list_quickly_without_hashing` in
`nvmod-downloads`, is known to fail under load and gets one retry; nothing else is retried.
`exe_version::tests::every_single_byte_flip_of_the_version_block_is_survived` in `loot-api` takes
32 s alone and over 180 s on a busy machine, so it gets ten periods before it is terminated. Test
runs pass `--tests`: it selects the same test binaries as the default but does not build the
examples, which `cargo test` and so nextest build otherwise. Nextest never runs doctests, so no
doctest runs twice; today three exist, none is run by any command here, and the one in
`crates/ttwright-api/src/api.rs` does not compile (`cargo test --doc -p ttwright-api`).

A test that needs the player's own game files lives in its own integration test binary
(`tests/game_data*.rs`) and has `game_data` in its name. Such tests belong to the test group
`game-data` and run one at a time. In an ordinary run they skip with a clear message when
`NVENGINE_GAME_DATA` is not set. The `game-data` profile selects only them; in that lane a
missing corpus is a failure. The T3 lane is the one command `cargo xtask game-data` (variables
and checks in [testing.md](testing.md), "The game-data lane"), on a machine that has the game:
the `game-data` job of `nightly.yml` (switched on when a runner with the label exists) calls it, and a developer runs it before a reader of game
files lands.

## What is switched off until its input exists

| Part | Waits for |
| --- | --- |
| The fuzz job in `nightly.yml` | The first `fuzz/Cargo.toml` |
| Test levels T3 and T4 in `nightly.yml` | Registered self-hosted runners |
| The clone check and `claim-scope` in the Guard job | The fingerprint artifact (phase 11) and the claim workflow (phase 3) |
| Building, signing and publishing installers in `release.yml` | The owner's test of a local build, and the legal review |

## Not carried yet

Workflows of the repositories this one was seeded from that have no counterpart here after the
workflow security, secret scan and daily advisory run were carried. Each needs what is listed
before it can run.

| Workflow | What it did | What it needs here |
| --- | --- | --- |
| Weekly real masterlist (`masterlist.yml` of loot-rs) | Downloaded the current falloutnv masterlist into the runner's temporary folder and ran the three ignored `real_masterlist` tests on it; never committed | A schedule in its own workflow (a failure must not hold back the Pages deploy), a pinned branch of `loot/falloutnv` as an input, and the tests of `crates/loot-api/tests/real_masterlist.rs` run with `--run-ignored only` and `LOOT_RS_MASTERLIST` set. No secret. The data stays out of the repository (`docs/components/loot.md`). |
| Renovate relock (`renovate-relock.yml` of the four Rust repositories) | Relocked `Cargo.lock` on a Renovate pull request that the release-age setting refused | The shared reusable workflow of the owner's organisation or a copy of it, a GitHub App with `contents: write` and `pull-requests: write`, and two new secrets (`RELEASE_APP_ID`, `RELEASE_APP_PRIVATE_KEY`). It also needs the lock-file rule (`cargo xtask lock-diff`) to accept a relock by that app. Not added: it would be a new permission and new secrets. |
| Resource-limit run (`prlimit --as=536870912`, `task limits` of loot-rs) | Ran the resource-limit test binaries one at a time under a 512 MiB address-space limit, so that a regression fails instead of swapping | A Linux-only nightly job that builds the test binaries with `--no-run`, finds them with `--message-format=json` and runs each under `prlimit --as=536870912 -- <binary> --test-threads=1`. The binaries are `crates/loot-cli/tests/limits.rs`, `crates/loot-core/tests/limits_sort.rs` and `crates/loot-api/tests/limits_exe.rs`; each is in a different package, so the job names them by `--test` and package. `docs/components/loot/RESOURCE-LIMITS.md` describes the limits. |
| Fork branch sync (`upstream-sync.yml` of ttwright-rs) | Fast-forwarded an `upstream` branch to the SulfurNitride installer and opened a tracking issue | `contents: write` and `issues: write`, and a branch that this repository does not have. `cargo xtask upstream fetch` and the daily upstream digest (`digest.yml`) cover the reading side. |
| Timed fuzz run of `scripts/loot/fuzz-run.sh`, and the oracle (`oracle-trigger.yml`) | A fixed-time run of each fuzz target with the committed seeds; the differential test against libloot on a private runner | The nightly run already fuzzes each target for 60 seconds. The oracle needs a registered private runner and libloot from crates.io (`docs/components/loot/runbooks/private-oracle-runner.md`). |
| Pinned first-party actions | `digest.yml`, `imports.yml` and one step of `pr.yml` name `actions/checkout@v5`, `actions/github-script@v8` and `jdx/mise-action@v3` by a major tag | A commit pin for each, as every other workflow has; then the two exceptions in `.github/zizmor.yml` go. `zizmor` has since run (see the act section above): it reports the two dangerous triggers. |

## To prove on GitHub

Each row is a check from the plan's "done when" lists, or a risk found while writing the
files.

| Check | Where |
| --- | --- |
| A pull request touching one `raul` crate tests that crate and its dependents only | `pr.yml` |
| A documents-only pull request runs no Rust job | `pr.yml` |
| A pull request without the label `all-os` runs no macOS or Windows job; with the label it runs them on the affected crates | `pr.yml`, `check-os` |
| The merge queue's macOS and Windows test jobs run the platform-sensitive crates of their workspace, and the one with none succeeds with its notice | `merge-queue.yml` |
| A second run of an unchanged pull request is at least twice as fast as the first | `actions/setup` |
| A pull request touching `Cargo.lock` without the label `deps` fails | `pr.yml`, Guard |
| A pull request that changes two areas without the label `cross-cutting` fails | `pr.yml`, Guard |
| A pull request with a `.esm` file, a 50 MB file or an image off the allow-list fails | `pr.yml`, Guard |
| A commit with an agent trailer and one without both pass | `pr.yml`, Guard |
| A pull request from a fork runs with a read-only token and no secrets | `pr.yml` |
| A test pull request lands through the merge queue, and `Pipeline Complete` reports on the `merge_group` event | `merge-queue.yml`, ruleset |
| The ruleset JSON is accepted by `gh api repos/{owner}/{repo}/rulesets` | `rulesets/main.json` |
| The runners install Rust 1.100.1 from `rust-toolchain.toml` without a toolchain action, on all three platforms | all |
| The cooldown in `.cargo/config.toml` does not break a build from a committed lock file | all |
| The `build-dir` setting in `.cargo/config.toml` puts intermediate files outside `target/`; check that rust-cache still saves something useful, or set a build directory for CI | `actions/setup` |
| sccache gets hits with the `ci` profile on all three platforms | `actions/setup` |
| `jdx/mise-action` accepts `install_args` and installs only the named tools | `actions/setup` |
| nextest writes `target/nextest/ci/junit.xml` in both workspaces with `--config-file` | `pr.yml` |
| `cargo mutants --in-diff` with `--test-tool nextest` works per workspace | `nightly.yml` |
| `git log --author='\[bot\]' main` shows only queue squashes of bot pull requests | all |
| release-please in manifest mode handles crates whose version is `version.workspace = true`, across two workspaces | `release.yml` |
| The Pages site shows one bar group per product | `pages.yml` |

## Unverified points

- **Action inputs were not checked against each action's documentation**, only the pinned
  commits were (each resolved from the release tag with `gh api` on 2026-12-13):
  `jdx/mise-action` (`install_args`, `cache`), `Swatinem/rust-cache` (`workspaces`, `key`,
  `save-if`), `actions/download-artifact` (`pattern`, `run-id`, `github-token`),
  `googleapis/release-please-action` (`config-file`, `manifest-file`, `skip-github-release`).
- **tally's command line.** The `Catalogue ids` job runs `cargo xtask catalogue check --base`,
  which runs `tally check` on every catalogue (the lodwright evidence documents that were not
  brought over are the counted list in `catalogue/lodwright/known-gaps.tsv`). `pages.yml` runs `cargo xtask tally ingest --junit --os` and `cargo xtask tally report --catalogue
  --format`; the flags were run locally, the workflow itself has not run.
- **`report-skipped = "all"`** in the JUnit settings comes from the plan. nextest 0.9.152 loads
  the file without a warning and writes `target/nextest/ci/junit.xml` locally; that skipped
  tests really appear in the file is not checked, because no test skips yet.
- **The ruleset's field names** follow GitHub's ruleset export format from memory.
- **Renovate presets** (`config:recommended`, `helpers:pinGitHubActionDigests`) and whether
  Renovate reads the Cargo cooldown were not checked.
- **Security pull requests from Renovate** update the lock file by running Cargo, which reads
  the cooldown from `.cargo/config.toml`. Whether such a pull request can lock a fix younger
  than seven days is not checked; if it cannot, the procedure by hand applies.
- **release-please** has components `raul` and `nvengine`. `platinum-modsdk` from the plan has
  no crate yet, and `tally` is not one of them.

## Tool versions outside mise

Every action in the workflows is pinned to a verified commit. Three tools are used only by
`nightly.yml` and are installed there with `cargo install --locked --version …`:
**cargo-fuzz** 0.13.2, **cargo-mutants** 27.1.0 and **cargo-machete** 0.10.1. They are not in
`mise.toml`, so that a developer's `mise install` does not compile tools only the nightly run
needs. Renovate does not see these three versions; move them by hand.
