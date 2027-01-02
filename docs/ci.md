# CI

How the workflows in `.github/` fit together, and what is still unproven. The design and its
reasons are in section 11 of [PLAN.md](PLAN.md).

> **Published, proven in part.** Pull requests run `pr.yml` and land through the merge queue,
> and `pages.yml` deploys the site. The nightly run was green on 26 to 29 December 2026 and
> is red since 30 December only in the job "Fuzz the parsers"; a repair is on its way. What is
> left is under
> [To prove on GitHub](#to-prove-on-github) and in the issues [#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37) (pull requests),
> [#38](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/38) (guards), [#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39) (queue) and [#41](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/41) (Renovate).

## Workflows

| File | Runs on | Does |
| --- | --- | --- |
| `workflows/pr.yml` | Every pull request, or by hand for the [release pull request](features/releases.md) | Plans what the change affects, runs the guards, then formats, lints and tests only the affected crates, on Linux |
| `workflows/merge-queue.yml` | The merge queue | Every workspace in full, test levels T0 to T2, on Linux, macOS and Windows, and the front end |
| `workflows/nightly.yml` | Nightly, or by hand | Full tests on three platforms, fuzzing, mutation testing, unused dependencies |
| `workflows/caches.yml` | A push to `main` that changes a lock file or how caches are made, or by hand | Fills the Cargo caches again when a merge brought many new dependencies; see [Caches](#caches) |
| `workflows/advisories.yml` | Daily, or by hand | `cargo deny check advisories` on the lock files of the four workspaces; its own workflow so that a new advisory does not hold back the Pages deploy |
| `workflows/pages.yml` | A push to `main`, daily at 05:17 UTC, a change of a release, or by hand | Builds and deploys [the site](features/site.md); see [The site](#the-site). It does not use `workflow_run`, which zizmor refuses. |
| `workflows/release.yml` | A push to `main`, or by hand | Keeps the [release pull request](features/releases.md) up to date; after its merge makes the tags and releases and starts the builds |
| `workflows/release-labels.yml` | An issue gets or loses a milestone | Copies the milestone to the label `release:<product>-<version>`: `Raul 0.1` becomes `release:raul-0.1`. Any other `release:` label is taken off. It checks out nothing and may write issues only |
| `actions/graphics` | Used by the engine tests | A software graphics driver on Linux; see [The tests that draw](#the-tests-that-draw) |
| `actions/setup` | Used by the others | Pinned tools, the Cargo cache, and the compiler cache for a job that asks for it |
| `actions/window` | Pull requests and the merge queue | Format, Clippy and tests of Raul's window, and with `program` the window itself |
| `actions/python` | Pull requests and the merge queue | Format, Clippy and tests of the [library for Python](features/python-library.md), then the module is built and tested in Python |
| `rulesets/main.json` | Applied on 2026-12-15 | The rules for `main` |

`claims.yml` answers `/claim`, `/release` and `/handoff` on issues. Its `issue_comment` trigger is the one entry in `.github/zizmor.yml` (owner's decision, 2026-12-14): the job acts only for the author associations OWNER, MEMBER and COLLABORATOR (checked in the job condition and again in `.github/scripts/claims.js`), checks out the default branch and nothing from the event, has only the permissions it uses, and puts no comment text in a `run:`.

Other workflows in the folder (digest, imports) belong to phases 3 and 6 and are
described with them.

## The site

`pages.yml` gathers the data, builds one folder and deploys it:

1. It looks up the newest finished nightly run on `main` that kept test results of all three systems. The run may be red: one
   failed test or a fuzz target makes it so, and the results are still those of every test. With no such run in the
   last twenty, nothing counts as tested.
2. It fetches `progress/history.json` from the live site, the only place that has it. A site that is there without that file
   starts a new series. Any other failure stops the run, because a build without the history would lose it. To go on
   without it, run the workflow by hand with `new-history`.
3. `cargo xtask tally ingest`, `cargo xtask catalogue prepare` and `cargo xtask tally site` count the progress and add the day.
   `cargo xtask site-data` reads milestones, issues and releases from GitHub, with the token of the workflow, which may
   read issues and nothing more of them.
4. `pnpm build:site` puts it all into the pages, with the guide and the demo, and checks that no page asks another host for
   something.

A release runs the workflow on its tag, and the environment `github-pages` lets only `main` deploy. So for a release a small job
starts the workflow again on `main`. When a run fails, the site stays as it was, and the next run catches up.

## The pull request run

1. **Plan.** `cargo xtask affected --base <rev> --github-output` compares the pull request with
   its base and writes job flags: `rust`, `root`, `engine`, `root_filter`, `engine_filter`,
   `deny`, `fuzz`, `front_end`, `window` and `python`.
2. **Guard.** Always runs. It holds every check that protects the rules: game data and images,
   the sign-off, the upstream scan of the diff, the ledger, naming and file rules, the family
   dependency rules, the two workspaces staying in step, CODEOWNERS, the feature page index, the version rule of the
   contracts (`cargo xtask contracts`, [contracts.md](design/contracts.md#what-keeps-the-rule)), the agent projections, the
   lock-file rule, the one-area rule and the title. It also runs `cargo machete`, which refuses a
   dependency without a use, and the tests of the workflow scripts
   (`node --test .github/scripts/*.test.js`).
3. **Format, Clippy and tests.** Only when `rust` is true, and per workspace only when that
   workspace is affected. Clippy runs in a job of its own on Linux and checks all three systems
   (`.github/scripts/clippy-other-systems.sh`): what only macOS or Windows compiles, such as an
   import that is used on Linux alone, is refused here and not in the merge queue. The tests run
   through nextest. Two runners share the packages of the root workspace, and Cargo builds only the
   packages of the plan (`.github/scripts/packages.js`). Their temporary folder is a link: on macOS and
   Windows such a folder has two names, and a test that mixes them up fails here already.
4. **macOS and Windows.** Only when the pull request carries the label `all-os`: the tests of
   the affected crates. See [Which systems run where](#which-systems-run-where).
5. **Fuzz targets.** Only when `fuzz` is true: a file under `fuzz/` or `crates/<package>/fuzz/`
   changed, or a crate that a fuzz workspace depends on is affected. `cargo xtask fuzz replay`
   builds each target with `--locked` and the pinned toolchain as its libFuzzer binary, and runs
   every committed seed (`<fuzz workspace>/seeds/<target>/`) through it once. A target that does not
   build, a panic or a failed assertion fails the job and is named. It needs neither `cargo-fuzz`
   nor nightly. A target with no seed fails the replay. `cargo xtask fuzz check` only compiles the
   targets; it is for the desk, and CI does not run it, because it would compile everything twice.
6. **Front end.** Only when `front_end` is true: a file under `apps/raul-ui/` changed, or the program
   `raul` is affected. The steps are in `.github/actions/front-end/`: `pnpm install` from the lock
   file without the scripts of the packages, `pnpm verify` (lint, components, types, tests and the
   builds), `pnpm flows` (the demo in the Firefox that the runner has already, without a window), and
   `cargo xtask ui-schema --check`, which fails when the front end's copy of the job schema is not what
   `raul schema` prints, or when a text in the program names a command or an option that `raul` does not have.
   `apps/raul-ui/mise.toml` pins node and pnpm.
7. **Window.** Only when `window` is true: a file of `apps/raul-desktop/` changed, or a crate that the window is built
   from is affected. That folder is a workspace with a lock file of its own, so no other job sees that a change breaks it.
   The job runs format, Clippy and the tests of its library with `--locked`, on Linux. They need no screen and no web view,
   and a lock file that a manifest left behind stops here. A change of the front end alone does not start it, because the
   job above builds the front end for the window too. With the label `all-os` the job does what the merge queue does.
8. **Library for Python.** Only when `python` is true: a file of `python/` or the page of the library changed, or a
   crate that it is built from is affected. It is a workspace with a lock file of its own, like the window. The job runs on
   Linux, and with the label `all-os` on all three systems. It ends with `python/check.py`, which builds the module and
   runs the tests in Python, with the oldest Python that the library promises. `python/mise.toml` pins that Python and
   maturin, the build tool.
9. **Licences and advisories.** Only when a manifest or a lock file changed.
10. **Workflow security and secrets.** Always. `actionlint` and `zizmor --offline` (configuration
   `.github/zizmor.yml`) read the workflow files; `gitleaks git` (configuration `.gitleaks.toml`)
   scans the commits of the pull request. Both tools are pinned in `mise.toml`. Neither takes a
   secret or a permission beyond `contents: read`.
11. **Pipeline Complete.** Fails when any job failed or was cancelled. A skipped job passes: the
   plan decided the change cannot affect it. This is the only required check, so the list of
   required checks never needs editing when a job is added.

A pull request that changes only documents runs Plan, Guard, Workflow security, Secret scan and
Pipeline Complete, and no Rust job.

### Which systems run where

| Run | Linux | macOS and Windows |
| --- | --- | --- |
| Pull request | Clippy, and the tests of the affected crates; for the window its library; the library for Python | Clippy, from Linux. With the label `all-os`: the tests of the affected crates, the window, and the library for Python |
| Merge queue | Clippy and every test, also in the opened window | Clippy, from Linux, every test, and the window is built; the library for Python on Windows only, because macOS machines are few; [our own crates without optimisation](#our-own-crates-without-optimisation) |
| Nightly | Every test, also in the opened window | Every test, and the window is built |

The window is built and tested by `.github/actions/window/`. In the merge queue it builds the front end and the
program on all three systems. On Linux it then opens the window on a virtual screen and drives its page through the
web driver of WebKitGTK, with the packages of the runner's own system. No window is opened on macOS and Windows.

A test that fails only on macOS or Windows is thus found in the merge queue, and the pull request
drops out of it. Set the label `all-os` before the queue when a change touches paths, processes,
files that are in use, the store, or anything else that differs between systems. The label starts
no run by itself: set it, then run all jobs again.

No rule picks the crates to test on macOS and Windows. One was measured in December 2026: it marked
93 of 100 crates, with 99.3% of the tests, as dependent on the system, so it saves almost nothing.

### Where the time goes

Measured on 24 December 2026, on the pull request #346 and in the merge queue on #344, before #351 divided the
jobs. From the opening of a pull request to its merge it took 35 to 45 minutes.

| Job that ended last, before #351 | Time | Of which |
| --- | --- | --- |
| Pull request: Fuzz targets | 17 min | 9 min 48 s to compile every target, then 7 min to build and run the same targets |
| Pull request: Clippy and tests (root) | 8 min 35 s | 1 min 2 s Clippy, 5 min 44 s to build the tests, 1 min 15 s to run them |
| Merge queue: Tests (root, Windows) | 25 min 41 s | 3 min 28 s Clippy, 16 min 33 s to build the tests, 4 min 28 s to run them |

Measured again on 25 December 2026, with the jobs as #351 divided them:

| Run | Before | After | Runs measured |
| --- | --- | --- | --- |
| Pull request | 18 min 35 s to 20 min 21 s | 8 min 19 s to 11 min 11 s | #352, #364, #365 |
| Merge queue | 21 min 34 s to 24 min 6 s | 11 min 7 s to 19 min 12 s | #352, #357, #360 |

The slowest of the three queue runs waited: its last macOS job started after 9 min 34 s, because two other groups held
the macOS runners. One group takes three of them.

On 25 December the merge queue waited for the root tests on Windows: in three runs that day (#398, #401, #403) their
first part took 16 min 19 s, 20 min 34 s and 20 min 6 s, and no job of another system more than 13 min 25 s. So Windows
has three parts since #409.

The window (#438), code mods (#442) and the renderer (#449) made it slower again that day. Six runs that started between
14:52 and 15:50 UTC, before the changes of #463 (51802701328, 51806687072, 51806970640, 51809355287, 51809699788,
51809804930), took 28 to 34 minutes. Middle value in minutes, and the highest in brackets:

| Job | Waited for a machine | Worked |
| --- | --- | --- |
| Engine tests on Windows | 0 | 28 (28) |
| Window on Windows | 0 | 18 (23) |
| Root tests on Windows, three parts | 0 | 16 (19), 11 (12), 12 (14) |
| Engine tests on macOS | 9 (20) | 17 (17) |
| Window on macOS | 8 (20) | 13 (15) |
| Root tests on macOS, two parts | 8 (18), 11 (23) | 12 (15), 12 (16) |
| Engine tests on Linux | 0 | 13 (14) |
| Window on Linux | 0 | 11 (13) |
| Root tests on Linux, two parts | 0 | 8 (9), 9 (10) |
| Clippy, engine and root | 0 | 8 (9), 5 (5) |
| Front end | 0 | 8 (8) |
| Guard | 0 | 1 (1) |

Only macOS waits. GitHub gives five such machines to the whole repository at once, and a run asks for four, for 53 machine
minutes together. Windows needs 86 and Linux 61, and there are enough of those.

Since #470 the caches are filled right after such a merge. The first two runs with them began at 18:11 UTC on the same day
(A is 51827210312, B is 51827212475):

| Job | Worked before | Run A | Run B |
| --- | --- | --- | --- |
| Engine tests on Windows | 28 min | 3 min 35 s | 5 min 17 s |
| Window on Windows | 18 min | 3 min 21 s | 5 min 29 s |
| Root tests on Windows, three parts | 16, 11 and 12 min | 15 min 19 s, 11 min 57 s, 11 min 36 s | 11 min 47 s, 12 min 1 s, 7 min 31 s |
| Engine tests on macOS | 17 min | 3 min 4 s | 3 min 9 s |
| Window on macOS | 13 min | 8 min 5 s, before its cache was there | 4 min 11 s |
| Root tests on macOS, two parts | 12 and 12 min | 8 min 59 s, and 16 min 2 s without its cache | 9 min 8 s, 7 min 48 s |
| Engine tests on Linux | 13 min | 2 min 20 s | 2 min 8 s |
| Window on Linux | 11 min | 3 min 26 s | 4 min 10 s |
| Root tests on Linux, two parts | 8 and 9 min | 6 min 46 s, 6 min 52 s | 7 min 12 s, 8 min 43 s |

Run A took 21 min 30 s and run B 30 min 46 s, because the macOS jobs waited 3 to 18 minutes in A and 15 to 26 in B for
machines that other groups held. No other job waited longer than half a minute. The longest jobs are now the root tests on
Windows. A cache cannot help them any further: they compile no package of others, only our own crates, and those build
faster [without optimisation](#our-own-crates-without-optimisation). One job of run A was refused its cache
([why](#why-only-the-fuzz-targets-use-sccache)).

Both changes are in the next five runs, from 20:09 to 20:36 UTC on the same day (51841340097, 51841408445, 51842071412,
51844504277, 51844506593). They took 33, 35, 27, 14 and 21 minutes. Middle value in minutes, and the highest in brackets:

| Job | Waited for a machine | Worked |
| --- | --- | --- |
| Engine tests on Linux, macOS, Windows | 0, 13 (23), 0 | 3 (3), 3 (3), 4 (5) |
| Root tests on Linux, two parts | 0 | 7 (9), 8 (9) |
| Root tests on macOS, two parts | 7 (20), 9 (17) | 7 (7), 6 (7) |
| Root tests on Windows, three parts | 0 | 7 (8), 6 (7), 7 (8) |
| Window on Linux, macOS, Windows | 0, 11 (25), 0 | 11 (15), 11 (13), 15 (17), all without their cache |
| Clippy, engine and root | 0 | 5 (5), 5 (5) |
| Front end | 0 | 10 (12), without its cache |

A run needs 27 minutes of macOS machines in place of 53, and 38 of Windows in place of 86. The window should take off
another 7 and 10: its cache and that of the front end were missing by [a fault of ours](#a-cache-that-was-never-saved). What
is left is the wait for macOS, and only [more machines](#what-only-the-owner-can-change) or fewer runs shorten it.

A run then asked for four macOS machines, two of them for the root tests. One machine for those would not help. By an
estimate from the times above, the last macOS job of a single group ends after 6 minutes with four machines and after 10
with three. With five groups at once it is 20 minutes against 22. Since 2 January 2027 it asks for five: the engine, which
draws now, took 28 minutes on one ([every part asks for the same features](#every-part-asks-for-the-same-features)).

Measured again on 2 January 2027, with `gh run view` on three runs of the merge queue; each number is the time of the
job:

| | #945 (run begun 05:37 UTC) | #944 (05:49) | #948 (07:22) |
| --- | --- | --- | --- |
| The whole run | 51 min 47 s | 30 min 56 s | 17 min 0 s |
| Windows, engine, longest of five parts | 51:34 | 29:25 | 10:52 |
| Windows, root, longest of three parts | 14:32 | 22:34 | 15:45 |
| macOS, engine | 29:14 (one part) | 28:15 (one part) | 16:50 (longest of two) |
| macOS, root, longest of two parts | 19:42 | 19:46 | 14:04 |
| Linux, engine | 19:02 | 16:32 | 15:44 |
| Linux, root, longest of two parts | 14:06 | 9:52 | 10:52 |

#944 keeps the caches good for longer than a week, and #948 lets every part of the engine ask for the same features, so
that no part builds Bevy again; #948 also gives macOS a second part. The longest job of a pull request was 27:25 in #944
and 17:04 in #948. The Linux engine job was the longest one of a pull request and the one that differed most: 17 min in
#948, 31 min in #950 and 38 min in #949. Of the 31 minutes of #950 the build took 3 and the tests 27 1/2, because the
tests that draw take turns and the processor draws for them: `nvengine-render-wgpu` 8 min, `nvengine-wgpu-preview` 5,
`nvengine-wgpu-water` and `nvengine-app` 4 each. So this job has three parts in a pull request and two in the merge
queue, dealt out by the same weights as on Windows. With three parts the longest took 14 min 8 s in #951, and the others
8 min and 7 min 27 s.

The aim of the plan, two minutes for the unit tests of a pull request, is not reached for a change that touches the
engine: the tests that draw are what is left. A change that touches no crate is done in a few minutes (the fast path of
#76).

Three things followed from the first measurement:

- **The compiler cache cannot help the tests much.** 955 of the 1,326 compile steps of the Windows job are test
  programs, and those are never cached. So several runners share the packages (`packages.js` deals them out by the
  number of their programs, and the crates that draw by the time of their tests), and a job does one thing.
- **The store of the cache is small.** GitHub keeps 10 GB. Pull requests had filled 4.9 GB of it with copies of the tools
  that no other run can read, which pushed out what `main` had saved. Only a run on `main` writes now.
- **Only a run on `main` can fill the cache of the fuzz targets**, so the nightly run has the job as well. The same holds
  for the front end, and for the window since #463.

### The tests that draw

`engine/crates/nvengine-render-wgpu/tests/picture.rs` draws a made-up world and looks at the pixels. Where it finds no
graphics driver it leaves everything out and passes. The macOS and Windows machines of GitHub have a driver, and there the
test takes about one and two minutes. The Linux machines have none, and Linux is the only system of a pull request. So on 25
December 2026 #515 passed all its checks with a fault that this test finds.

The engine tests on Linux now install the software driver of Mesa first (`actions/graphics`), in pull requests, in the merge
queue and at night, there also for the mutants. After the engine tests `scripts/drawn.sh` reads the results and fails when
the test was left out all the same; the mutation job has no such look. With this driver the test took 57 seconds on a
machine of GitHub (51848019052), and 11 seconds with four threads of a developer's machine.

No machine of GitHub has a graphics card, so a fault that only a real card shows is found by a person at a screen. On a
machine of your own the test takes the driver it finds. `VK_DRIVER_FILES` with the path of `lvp_icd.x86_64.json` picks the
software driver of Mesa.

On the Windows runners the shaders are built with the DXC of the Windows SDK when it has one: `.github/scripts/dxc.sh` finds
the newest `dxcompiler.dll` and `dxil.dll` under the SDK, puts them on `PATH` and sets `WGPU_DX12_COMPILER` in every job that
runs engine tests on Windows. When the SDK has no such pair, the tests go on with the old FXC and the script says so in one line.
Measured on the seven slowest drawing tests (#936): 923 s with FXC, 376 s with the DXC of the SDK.

### What only the owner can change

Nothing here is done. Each needs a setting of the repository, money, or a decision on what the queue may leave out.

| What | Gain | Price | Recommendation |
| --- | --- | --- | --- |
| Ask GitHub Support for more macOS machines. Every plan below Enterprise has five at once, and [Support can raise it](https://docs.github.com/en/actions/reference/limits) | Twice the machines halve the wait when several groups are in the queue | A ticket. GitHub may say no | Do it |
| No tests on macOS and Windows for a change of documents alone | 8 of the last 60 merges, each a whole set of macOS and Windows jobs | Linux still runs every test, so what remains is a test that reads a document and fails on macOS or Windows alone, for example on a line end. The nightly run finds it, after the merge | Do it |
| No engine tests and no window on macOS and Windows for a change that cannot reach them (`cargo xtask affected`) | Beyond the row above, 8 of 60 merges leave out the engine and 7 the window: about 4 minutes of a machine each once the caches are filled | The same, and a mistake in how the plan follows the crates | Not now. It saves too little |
| Build fewer groups at once (`max_entries_to_build`, 5 today) | Less work is thrown away when a group fails | Machines are given out in the order of the groups already, so a group that passes is no faster | Leave it |
| Merge when only the last group of several is green (`grouping_strategy: HEADGREEN`) | A group that fails by chance no longer stops one behind it that holds the same change and passes, as with #461 and #465 on 25 December. By GitHub's documentation, not tried here | As many runs as before, and `main` can hold a commit that failed by itself | Not now. First repair the tests that fail by chance, as #475 and #480 do |
| Larger macOS machines | 5 cores for 3 | [$0.102 a minute](https://docs.github.com/en/billing/reference/actions-runner-pricing), also for a public repository, and they count among the same five | No |

### When a group fails

A pull request that fails in the queue holds up all that wait behind it: their groups are built anew without it, from the
start. GitHub takes it out only when `Pipeline Complete` is red, and that waits for every job. Of the 70 runs up to
25 December 2026, 16:47 UTC, 10 failed:

| Run | First job that failed | End of the run | macOS machine minutes in between |
| --- | --- | --- | --- |
| 51811876066 (#461) | after 8 min | after 34 min | 65 |
| 51747899659 (#412) | after 4 min | after 15 min | 18 |
| 51746277099 (#406) | after 5 min | after 17 min | 14 |
| 51696169016 (#365) | after 12 min | after 20 min | 13 |
| The six others | after 9 to 14 min | after 13 to 17 min | 0 to 6 |

So the tests, the window, the library for Python and the front end are one matrix of jobs, and the first that fails stops
the others. `Pipeline Complete` is red as before, only sooner. What is lost is a part of the report: a job that was stopped
does not say what else would have failed. Its own tests a job runs to the end. To see everything at once, set the label `all-os` and run
all jobs of the pull request again. Clippy and Guard stop nothing. They end within 9 minutes, and in none of the ten runs was
it one of them that failed.

In two of the ten a test failed that passed in the next run with the same change:

| Test | Where | Why, and its repair |
| --- | --- | --- |
| `raul-jobs play::tests::needs::the_raul_that_waits_for_a_game_hears_that_it_has_to_stop` | Linux, #461. It passed on all three systems in the group of #465, which holds #461 | The wish to stop came 200 ms after the start, on a slow machine before the game ran (#475) |
| `loot-api::api_control a_sort_cancelled_at_its_first_progress_report_stops_within_a_second_and_writes_nothing` | Windows, #424, beside a real failure of the group before it | It took 1.016 s, and its bound was one second (#480) |

### Runs of groups that the queue gave up

When a pull request leaves the queue, GitHub deletes the branches of its group and of those behind it, and builds the ones
behind it anew. It does not stop the runs of the deleted branches. On 25 December 2026 the first runs of #412 and #424 went on
for ten minutes beside the second ones and took 16 and 19 machine minutes on macOS. When #461 was given up at 16:40 UTC,
three such runs went on. One of them (51814392969) took another 24 machine minutes on macOS until it was stopped by hand,
while eleven jobs waited for such a machine.

So every run of the queue has a job that stops those runs. It cannot stop one that the queue still needs:

- It stops a run only when the branch of its group is gone. The queue deletes the branch when it gives a group up, or after it
  has merged it, and only the result of a group that has a branch can lead to a merge.
- It reads the list of runs before the list of branches, and leaves runs alone that are newer than its own. So a group that
  begins in that moment is safe.
- When GitHub does not answer, or the list lacks the branch of its own group, it stops nothing.

When no new group begins, for example after somebody took the last pull request out of the queue, the old run goes on. Then
no other group waits for its machines.

In the three cases above the branches were gone two seconds or more before the new runs began. A stopped run is red, and no
group is left that this could hold back. It leaves no half cache behind, because the merge queue saves none. The job is not
part of `Pipeline Complete`: when it fails, both runs go on, as before.

To stop a run the job needs the right `actions: write`, with which one can also start runs and delete caches. No other job of
the queue has it. This one checks nothing out, uses no action, and reads nothing that the author of a pull request writes:
the name of a branch of the queue holds only a number and a commit.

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

## Mutation testing at night

`cargo-mutants` puts small faults into the Rust code that changed in the last day and runs the tests
against each one ([testing.md](testing.md#mutation-testing)). What no test noticed is written to one
issue, "Surviving mutants of the nightly runs", by `.github/scripts/mutants.js`. The script changes
that issue every night. It opens one only when there is none and a mutant went unnoticed, and a night
without changed code leaves the issue as it is.

- The run stays green when mutants go unnoticed. It is red when the tests fail without a mutant, or
  when the tool does.
- The root workspace gets 150 minutes and the engine 60. On a day with more mutants than that, their
  order is random, and the issue says how many were not tried.
- The token that may write issues belongs to a job of its own, which runs no code that was built from
  the repository.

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
| Tests (root, Linux), then with Clippy in the same job | Clippy (2 min) and 5628 tests (2.5 min) pass uncached on arm64. The job fails only at "Upload test results": `actions/upload-artifact` needs `ACTIONS_RUNTIME_TOKEN`, which act does not set unless started with `--artifact-server-path`. Act only; the workflow is right. |
| Tests (engine, Linux), then with Clippy in the same job | The same: Clippy (1 min) and 33 tests pass, then the artifact upload fails for the same reason. |
| Tests (macOS, Windows) | Cannot run: act has no macOS or Windows runner. |
| Fuzz targets | Passes (it ran `fuzz check` and `fuzz replay` then; now it runs `fuzz replay` alone). |
| Licences and advisories | Passes. |
| Workflow security | Passes `actionlint` and `zizmor --offline`: no error, one approved ignore (`issue_comment` in `claims.yml`). zizmor 1.33.1 still exits 12 for its 11 low-severity `self-repository` hints (`uses: ./.github/actions/setup`); the suggested `$/` spelling is rejected by actionlint 1.7.12, and `--min-severity medium` was not approved, so this is open for the owner. |
| Secret scan | Passes, but scans 0 commits: the copy of the work folder act mounts has no commits between `BASE` and `HEAD`. Run `gitleaks git` by hand for a real result. |
| Catalogue ids | Passes. |
| Pipeline Complete | Not run: it needs every job above, and the matrix jobs fail in act at the artifact upload. |

The same commands run without act are the "done when" list of the end-to-end task: `cargo xtask lint`, `deps`,
`guard`, `catalogue check`, `fuzz check` and the rest of the Guard job, `cargo deny check`, `actionlint` and `zizmor`.

## Rules the workflows keep

- **Least privilege.** Every workflow starts from `contents: read`. Only a job that needs more gets more, such as the
  release jobs (pull request, tags and releases; starting other workflows), the Pages deploy job, and the job of the merge queue that stops the runs of groups
  that were given up. That one checks nothing out.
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

- **Compiler cache:** sccache as `RUSTC_WRAPPER`, backed by the GitHub Actions cache, for the fuzz targets alone; see
  [Why only the fuzz targets use sccache](#why-only-the-fuzz-targets-use-sccache).
- **Cargo cache:** `Swatinem/rust-cache`, keyed per workspace, saved only from `main`, because GitHub lets no
  other run read what a pull request or the merge queue saves.
- The local build cache (mr-boxington) is not installed in CI. Whether its action replaces
  the two is step 6 of the rollout in section 12.6 of the plan. Never save the
  same data with two actions.

The rule in `AGENTS.md` against setting `RUSTC_WRAPPER` is about a developer's shell, where it
would switch the local cache off. CI sets it on purpose, for the fuzz targets.

### Why only the fuzz targets use sccache

Every job had it until #463. In the logs of 40 runs of the merge queue (24 and 25 December 2026) it found almost nothing:

| Job | Jobs | Crates found in sccache |
| --- | --- | --- |
| Clippy | 79 | 99 of 62,463 (0 %) |
| Root tests on macOS and Windows | 184 | 1,346 of 22,679 (6 %) |
| Root tests on Linux | 78 | 1,097 of 9,205 (12 %) |
| Engine tests on macOS and Windows | 73 | 878 of 10,218 (9 %) |
| Engine tests on Linux | 39 | 2,355 of 7,750 (30 %) |
| Window | 38 | 2,475 of 23,204 (11 %) |
| Front end | 40 | 3,538 of 6,830 (52 %) |
| Guard | 40 | 4,287 of 4,382 (98 %) |
| Fuzz targets, on pull requests | 8 | 5,110 of 7,254 (70 %) |

Programs are never in it, and what else a test job builds differs from the crates that the last run on `main` built.

It cost more than its 2 GB of the store. Every crate is a request, 5,000 to 6,000 of them in one run, and GitHub answers
1,500 downloads a minute for a repository. In 8 of the 40 runs it then refused the Cargo cache to 16 jobs, with "Too Many
Requests". Such a job builds every dependency again: the second part of the root tests on Windows took 15 to 21 minutes
three times, where its median is 12 min 32 s, and the first part on macOS 18 min 51 s instead of 11 min 47 s. It is worst
when the queue builds several groups at once, as it does after one was thrown out. At 16:40 UTC on 25 December it began four,
and in the first two (51816132053, 51816135117) five jobs were refused a cache that was there. The engine tests had just got
a new one: the job on Linux read it and took 2 min 13 s, the one on macOS was refused, compiled 390 packages and took
10 min 17 s.

Guard reads the Cargo cache that the site saves. The front end builds about 90 of our own crates more; it is not the job
that a run waits for. The targets of the fuzz workspaces have build folders that no Cargo cache holds, so they keep sccache.
That is about 900 requests for a job, spread over minutes, and only in a pull request that touches a target.

### Our own crates without optimisation

No cache keeps our own crates, so every test job compiles them. The profile `ci` optimises them a little, and most of that
time goes there. The jobs on macOS and Windows, and the tests of a pull request, now build them without optimisation and
without debug information: `packages.js unoptimised` prints the settings, and the job gives them to Cargo with `--config`.
Measured on one Linux machine, in seconds of processor time, with the packages of others already built:

| Our crates and their tests | Before | Without optimisation |
| --- | --- | --- |
| Build of the root tests | 1,371 | 439 |
| Run of the root tests (7,508) | 474 | 524 |
| Build of the engine tests | 122 | 64 |
| Build of the window's library | 435 | 89 |

- **What is lost.** Optimised code of our own crates no longer runs on macOS and Windows in the queue. A test that fails
  only with optimisation and only there shows up in the nightly run, after the merge. Such a test needs an error of the
  compiler or a race, because the checks for overflow and `debug_assert!` are the same in both builds and `unsafe` is
  forbidden. Two crates may use it: `ttwright-media` stays optimised, and `raul-testkit` only sets variables before a test
  program starts. In the queue Linux still tests the optimised build, and the nightly run does on every system.
- **Ten more crates stay optimised**, such as `loot-core` and `lodwright-gen`. They calculate much, and without
  optimisation the longest test took 90 seconds instead of 21. The tests of the made-up town took 433 s on Linux without
  optimisation and 156 s with `nvdev-town` and `nvdev-materials` optimised. A new crate of that kind belongs in the list
  in `packages.js`.
- **The caches stay the same.** The settings name our crates one by one. The engine and the window take theirs from
  `crates/`, and Cargo counts those as dependencies, which it would optimise fully. The packages of others keep their
  settings, and after each measurement above Cargo had compiled none of them again.

### Every part asks for the same features

The Cargo cache holds what the whole workspace asks of the packages of others. A part that names only some of our crates
asks for less, and Cargo builds what the cache does not hold again. In the [run of #944](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53256319472)
four of the five engine parts on Windows built about 152 packages of others again, 15 to 21 minutes each, where the fifth
built one, in 1 min 49 s. Without `nvengine-codemod-wasm` seven small packages (`syn`, `hashbrown`, `smallvec`, `bumpalo`,
`toml_datetime`, `windows-sys`, `bevy`) lose a feature, and everything above them is built again, with all of Bevy. So
every part that is not the whole workspace names that crate as well, and nextest leaves its tests out with
`-E !package(=nvengine-codemod-wasm)`: they run only in the part that holds it. Cargo's own setting,
`resolver.feature-unification`, would do the same, but 1.100.1 has it only behind `-Z`, and the pinned toolchain is
stable. When a part builds packages of others again, compare the plans: `cargo +nightly build --tests
--unit-graph --locked -Z unstable-options` with the `-p` of the part, and the same command with `--workspace`, and look which
packages of others have other features. `--tests` belongs to it, because the jobs build tests. `--unit-graph` needs the nightly
channel.

### When dependencies change

The Cargo cache keeps the built dependencies and none of our own crates. Its name holds a sum of the manifests and
lock files. When they change, a job takes the newest cache of its workspace and system and compiles only the packages
that are new or that depend on them. So a small change costs seconds. A large one costs every run, until a run on `main`
has saved the result.

Code mods and the renderer (#442 and #449, 25 December 2026) were such changes of the engine:

| Engine tests | Packages of others compiled | Working time | Of which the tests | Run |
| --- | --- | --- | --- | --- |
| Windows, cache up to date | 0 | 3 min 7 s | 2 s | 51760341076 |
| Windows, after the renderer | 229 | 27 min 55 s | 24 s | 51806970640 |
| macOS, cache up to date | 0 | 3 min | 2 s | 51760341076 |
| macOS, after the renderer | 238 | 17 min 20 s | 14 s | 51806687072 |

The nightly run saves such a cache, but it is up to a day away. So `caches.yml` runs on every push to `main` that changes a
lock file of the root workspace, the engine, the window or the library for Python. It counts the packages of others that
must be compiled again: the new and changed ones, and those that depend on them. From 20 on it builds that workspace on all three systems and saves the
result, which costs one macOS machine for each workspace. Of the 60 merges before #463 four were that large, among them
#442 (132 packages) and #449 (78). A change of the toolchain or of the setup action can give every cache a new name, so
then all are filled. It can also be started by hand, on `main`. The front end builds a part of the root workspace on Linux
alone and is filled together with it.

It does not see a feature that is switched on in a manifest without a change of the lock file. And when it fails, the caches
stay as they were. Both last until the next night at most.

### When the files turn a week old

rust-cache restores a cache whose name does not fit exactly, and then deletes what is older than a week from its build folders
(`src/restore.ts` and `src/cleanup.ts` of version 2.9.3). A package of somebody else that was built once keeps its time from
cache to cache. So a week after they were built, every run whose manifests or lock files differed from those of `main`
compiled all of them again, although the cache was there and its log said "Restored". It began on 1 January 2027:

| Engine tests, one part of three on Windows | Packages compiled | Of others | Build | Pull request |
| --- | --- | --- | --- | --- |
| 22:29 UTC, the name fits | 88 | 9 | 2 min 49 s | #930 |
| 23:02 UTC, the name does not fit | 561 | 482 | 21 min 42 s | #925 |

So each job that saves a cache which other runs read ends with `.github/scripts/cache-age.sh`. It gives all files of the
build folders the present time, one time for all of them, because Cargo builds a package again when something it depends on is
newer.

One case is left. A cache whose name still fits is not saved again. So when no manifest and no lock file changes on `main` for a
week, the next change finds old files and compiles everything, until the night after it is merged.

### A cache that was never saved

From #489 until #463 the window and the front end compiled everything in every run, and `caches.yml` ended green all the
while. rust-cache saves in a step after the job. The setup action gave it `save-if` with a look at its own input
`cache-save`. The window and the front end are actions that use the setup action, and for them GitHub reads `inputs` in that
later step from the outer action, where there is no such input. So the condition was false, and nothing said so: the step
ends after a fifth of a second. Jobs that use the setup action themselves were not hit. The condition now stops only at a
plain "false". After a change of these actions, look at the list of caches (`gh cache list --key v0-rust-window`) and not at
the colour of the run.

### What the store holds

GitHub keeps 10 GB for a repository. Above that it takes away what was not read for the longest time. So a cache that
every run reads stays, also when the store is full, and what goes first is the cache of an earlier day.

Sizes on 25 December 2026, 18:40 UTC, of the newest of each, for Linux, macOS and Windows:

| Cache | Size | Worth its room |
| --- | --- | --- |
| Engine | 853, 935 and 1,205 MB | Yes. Without it the engine tests took 13, 17 and 28 minutes, with it 2, 3 and 4 to 5 |
| Root | 516, 505 and 652 MB | Yes. 3 to 9 minutes for each of the seven test jobs |
| Window | 628, 469 and 637 MB | Yes. Without it the job took 11, 13 and 18 minutes, with it 3 to 5 on Linux and Windows |
| Front end | 381 MB | Yes. Read by every run |
| `xtask` | 292 MB | Yes. Read by Guard, and by three jobs of every pull request |
| Fuzz targets | 240 MB, and what sccache holds for them | Yes, for pull requests that touch a target |
| Tools of mise | 562 MB in five entries | Yes. Read by every job |
| sccache for all other jobs | 2,700 MB in 2,070 entries | No. Gone since #463 |

Together that is about 8 GB. When a lock file changes, a second copy of its cache comes beside the first, up to 3 GB, and
the store can be full until the older one is taken away. No run reads that one any more, so it goes first.

A workflow that runs on every push to `main` must not save a Cargo cache. The one for the site did: on 25 December 2026
it had filled 2.4 GB with nine copies of the same tools in seven hours, because nearly every merge changes a manifest or a
lock file. Now only its daily run and a run by hand save one, and the jobs Plan, Guard and Catalogue ids read it.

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
| Test levels T3 and T4 in `nightly.yml` | Registered self-hosted runners; the two jobs are comments |
| The clone check in the Guard job | The fingerprint artifact (phase 11) |
| `imports.yml` | Its variable (`IMPORTS_ENABLED`); every run so far was skipped |
| The programs of a release: `packages.yml`, which `release.yml` starts | The file itself ([releases](features/releases.md)) and the owner's test of a local build; the legal review is done ([ADR 0063](adr/0063-the-legal-review-is-done.md)) |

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
| Pinned first-party actions | `digest.yml` named `actions/checkout@v5` and `actions/github-script@v8`, and one step of `pr.yml` named `actions/github-script@v8`, by a major tag; all three are pinned to a commit now, at the pins every other workflow uses. `imports.yml` still names `actions/checkout@v5` and `jdx/mise-action@v3` by a major tag | A commit pin for the two of `imports.yml`. The repository pins `actions/checkout` at v7.0.1 and `jdx/mise-action` at v5.6.0, and no pin of the same major (v5, v3) exists here to take, so pinning them means moving `imports.yml` to those majors: a change of its own. The two exceptions in `.github/zizmor.yml` stay until then. `zizmor` has since run (see the act section above): it reports the two dangerous triggers. |

## To prove on GitHub

Each row is a check from the plan's "done when" lists, or a risk found while writing the
files. The third column says what had shown it by 1 January 2027.

| Check | Where | Shown by |
| --- | --- | --- |
| A pull request touching one `raul` crate tests that crate and its dependents only | `pr.yml` | Shown: [#475](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/475) changed a test of `raul-jobs`; Plan chose it and the crates that use it, and no engine test ([run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/51817025811)). [#484](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/484) did the same for `raul-runner` |
| A documents-only pull request runs no Rust job | `pr.yml` | Shown: [#735](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/735) changed only `.md` files; every Rust job was skipped ([run 52026972712](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/52026972712)) |
| A second run of an unchanged pull request is at least twice as fast as the first | `actions/setup` | Not shown, and not to be expected as written: a pull request saves no cache, so both runs read the same cache of `main`. What is shown is the gain from that cache ([Caches](#when-dependencies-change)). Trial: run all jobs of a green run again and compare the two times |
| A pull request touching `Cargo.lock` without the label `deps` fails | `pr.yml`, Guard | Shown: [#923](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/923), refused by "Lock files change only in dependency pull requests" ([run 53191063516](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53191063516)) |
| A pull request with a `.esm` file, a 50 MB file or an image off the allow-list fails | `pr.yml`, Guard | Shown: [#920](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/920), refused for a `.esm` file, an image, a file over the limit of 1 MiB (1.1 MB was tried) and a plugin under another name ([run 53191037039](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53191037039)) |
| A commit with an agent trailer and one without both pass | `pr.yml`, Guard | Half shown: commits without one pass. No commit of a merged pull request has a `Co-authored-by` trailer. Trial: a draft pull request with one signed-off commit that has such a trailer; Guard must pass |
| A pull request from a fork runs with a read-only token and no secrets | `pr.yml` | Not shown: no pull request came from a fork. Trial: open one from a fork and read the token permissions at the start of a job's log |
| The runners install Rust 1.100.1 from `rust-toolchain.toml` without a toolchain action, on all three platforms | all | Shown: the test jobs on Linux, macOS and Windows of a merge queue run build with 1.100.1 ([run 52868168015](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/52868168015)) |
| The cooldown in `.cargo/config.toml` does not break a build from a committed lock file | all | Shown: the same run built on all three from the committed lock files and passed ([run 52868168015](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/52868168015)) |
| The `build-dir` setting in `.cargo/config.toml` puts intermediate files outside `target/`; check that rust-cache still saves something useful, or set a build directory for CI | `actions/setup` | No longer applies: there is no `build-dir` setting ([ADR 0023](adr/0023-no-build-dir-template.md)). rust-cache restored 391 to 510 MB on the three systems ([run 52868168015](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/52868168015)) |
| sccache gets hits with the `ci` profile on all three platforms | `actions/setup` | No longer so as written: only the fuzz targets use sccache, on Linux, with hits. On all three it found little before it was taken out ([measured](#why-only-the-fuzz-targets-use-sccache)) |
| `jdx/mise-action` accepts `install_args` and installs only the named tools | `actions/setup` | Shown: in the logs of the test jobs it runs `mise install` for nextest alone ([run 52868168015](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/52868168015)) |
| nextest writes `target/nextest/ci/junit.xml` in both workspaces with `--config-file` | `pr.yml` | Shown: a nightly run kept `junit-root-*` and `junit-engine-*` for all three systems ([run 53120859809](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53120859809)) |
| `cargo mutants --in-diff` with `--test-tool nextest` works per workspace | `nightly.yml` | Shown: the artifact `mutants` holds results of the root and of the engine workspace ([run 52083367865](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/52083367865)) |
| `git log --author='\[bot\]' main` shows only queue squashes of bot pull requests | all | Not shown: `main` has no commit of a bot yet, because no pull request of a bot was merged. Trial: run the command after the first Renovate pull request is merged |
| release-please opens one pull request that writes the two `version.txt` files, and a run of `pr.yml` started by hand counts as its required check ([the trial](features/releases.md#a-trial)) | `release.yml`, `pr.yml` | Shown for the pull request: [#934](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/934) opened after the merge of [#925](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/925) with both `version.txt` files and the manifest, and its [run](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53218921505) began by itself, because the app of the releases opened it. Not shown: the run started by hand, which is needed only without the app, and a release |

## Unverified points

- **Action inputs.** Every input that the workflows and actions give to an action is declared in
  that action's `action.yml` at the pinned commit (compared on 1 January 2027).
  `actions/create-github-app-token` marks `app-id` as deprecated in favour of `client-id`.
- **tally's command line.** The `Catalogue ids` job runs `cargo xtask catalogue check --base`,
  which runs `tally check` on every catalogue (the lodwright evidence documents that were not
  brought over are the counted list in `catalogue/lodwright/known-gaps.tsv`). `pages.yml` runs `cargo xtask tally ingest --junit --os` and
  `cargo xtask tally site`; both were run locally on the results of a nightly run of 2026-12-24.
- **`report-skipped = "all"`** works: the JUnit file of the root tests on Linux of a nightly run
  has skipped tests in it ([run 53120859809](https://github.com/JorisJonkers-dev/rauls-toolbox/actions/runs/53120859809)).
- **Renovate** reads the presets: its dashboard ([#1](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/1)) lists the pinning of actions
  that `helpers:pinGitHubActionDigests` asks for. The release age is at work there: on 1 January 2027
  `@antfu/eslint-config` 11.0.0, three days old, waited under "Pending Status Checks", and for `vue`
  and `vue-tsc` the dashboard offered 3.5.48 and 3.4.4 while 3.5.49 (one day old) and 3.4.5 (six days
  old) were out. Not seen: Renovate has opened no pull request yet, so no status of the release age on
  one, and nothing of the weekly schedule.
- **Security pull requests from Renovate** are not seen. Dependabot had open alerts with a fixed
  version for `katex`, `domutils` and `minimatch` in `apps/raul-ui/pnpm-lock.yaml` on 1 January 2027,
  and no security pull request existed. None of the three is a direct dependency of the front end.
  Such a pull request updates a lock file by running the package manager; for Cargo that reads the
  cooldown from `.cargo/config.toml`, and whether it can then lock a fix younger than seven days is
  not checked. If it cannot, the procedure by hand applies.
- **release-please** has components `raul` and `nvengine`. `platinum-modsdk` from the plan has
  no crate yet, and `tally` is not one of them. Its workflow was repaired in
  [#925](https://github.com/JorisJonkers-dev/rauls-toolbox/pull/925).

## Tool versions outside mise

Every action in the workflows is pinned to a verified commit. Two tools are used only by
`nightly.yml` and are installed there with `cargo install --locked --version …`:
**cargo-fuzz** 0.13.2 and **cargo-mutants** 27.1.0. They are not in
`mise.toml`, so that a developer's `mise install` does not compile tools only the nightly run
needs. Renovate does not see these two versions; move them by hand.
