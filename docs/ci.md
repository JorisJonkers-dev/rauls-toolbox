# CI

How the workflows in `.github/` fit together, and what is still unproven. The design and its
reasons are in section 11 of [PLAN.md](PLAN.md).

> **Nothing here has run on GitHub.** The repository is local and unpublished (decision 29).
> The workflow files pass `actionlint` and nothing more. Every row under
> [To prove on GitHub](#to-prove-on-github) is open until a run shows it.

## Workflows

| File | Runs on | Does |
| --- | --- | --- |
| `workflows/pr.yml` | Every pull request | Plans what the change affects, runs the guards, then formats, lints and tests only the affected crates, on Linux |
| `workflows/merge-queue.yml` | The merge queue | Both workspaces in full, test levels T0 to T2, on Linux, macOS and Windows |
| `workflows/nightly.yml` | Nightly, or by hand | Full tests on three platforms, fuzzing, mutation testing, unused dependencies |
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
   `deny` and `fuzz`.
2. **Guard.** Always runs. It holds every check that protects the rules: game data and images,
   the sign-off, the upstream scan of the diff, the ledger, naming and file rules, the family
   dependency rules, the two workspaces staying in step, CODEOWNERS, the feature page index, the agent projections, the
   lock-file rule, the one-area rule and the title. It also runs the tests of the workflow scripts
   (`node --test .github/scripts/*.test.js`).
3. **Format, Clippy and tests.** Only when `rust` is true, and per workspace only when that
   workspace is affected. Tests run through nextest with the filterset from the plan.
4. **macOS and Windows.** Only when the pull request carries the label `all-os`: the tests of
   the affected crates. See [Which systems run where](#which-systems-run-where).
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

### Which systems run where

| Run | Linux | macOS and Windows |
| --- | --- | --- |
| Pull request | Clippy, and the tests of the affected crates | Nothing. With the label `all-os`: the tests of the affected crates |
| Merge queue | Clippy and every test | Clippy and every test |
| Nightly | Every test | Every test |

A fault that shows only on macOS or Windows is thus found in the merge queue, and the pull request
drops out of it. Set the label `all-os` before the queue when a change touches paths, processes,
files that are in use, the store, or anything else that differs between systems. The label starts
no run by itself: set it, then run all jobs again.

No rule picks the crates to test on macOS and Windows. One was measured in December 2026: it marked
93 of 100 crates, with 99.3% of the tests, as dependent on the system, so it saves almost nothing.

### How a run sees the pull request

**What a pull request is compared with.** GitHub checks out the merge of the pull request with
`main` as it is now. Every job that compares runs `.github/scripts/pr-base.sh` first. It sets
`BASE` to the first parent of that merge, so only the changes of the pull request count, however
long it has been open. The base commit in the event stays at an older `main`. The script uses it
only when the checkout is not that merge, as in a local run with `act`, and then prints a warning.

**Labels.** Plan and Guard read the labels from GitHub when they start
(`.github/scripts/pr-labels.sh`), because the event misses a label that was set right after the
pull request was opened. A label set later starts no run: set it, then run all jobs again.

The pull request title and labels are untrusted text. They reach the scripts through
environment variables and are never written into a script by `${{ }}`.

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
