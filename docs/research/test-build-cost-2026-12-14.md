# What a test build costs, 2026-12-14

Measured on the base commit `c751272` (`main`), before any tooling change. The question: why does
testing a 61-line crate such as `nvbase-jobs` build 113 packages, what does the generated
`workspace-hack` crate (cargo-hakari) buy for that, and where else does a test build pay for more
than a normal build.

## How it was measured

- Machine: Apple M4 Max, 16 cores, macOS. **The machine was busy with other builds the whole
  time** (load average 24 to 46 on 16 cores, another worktree compiling at once; some runs log
  "Blocking waiting for file lock on package cache"). Read every time as rough, and compare the
  numbers of one round with each other, not with another round. Package counts do not depend on
  the load and are exact.
- **Cold** means a fresh, empty `CARGO_TARGET_DIR` under the scratch folder. **Warm** means the
  same command repeated in the same target folder with nothing changed.
- **The shared build cache (mbx) could not be switched off by setting `CARGO_TARGET_DIR`.**
  `docs/parallel-development.md` says that setting it switches the cache off; it did not: the
  first cold run in a fresh target folder logged `mbx[cache]: 110 hits, 0 misses`, and took 31 s
  to restore what a build would have compiled in 41 s. All numbers below therefore ran with plain
  rustup `cargo` (`~/.cargo/bin/cargo`, toolchain 1.100.1 from `rust-toolchain.toml`) put first on
  `PATH`, so that neither the mise wrapper nor the mbx runner is involved. No `mbx` line appears
  in any of those logs.
- "Packages built" is the number of `Compiling` lines of the cold run. A package with a build
  script or a proc macro counts once. "Build s" is cargo's own `Finished ... in` figure; "wall s"
  is the whole command, including `cargo metadata` and nextest start-up.
- Test profile: `[optimized + debuginfo]` (the workspace's own `dev` and `test` settings).
- Without `workspace-hack`: a copy of the worktree (`rsync` without `target/` and `.git`) in the
  scratch folder, in which `cargo hakari disable` emptied the hack crate. Nothing was committed or
  changed in the worktree.

Commands (`m.sh` is the small timing wrapper described above; every command ran alone):

```sh
cargo nextest run -p nvbase-jobs     # also -p nvdata-esm and -p loot-core; twice per target folder
cargo hakari disable                 # in the copy only
cargo nextest run -p loot-core --no-run && cargo nextest run --workspace --no-run   # one target folder
cargo nextest run --workspace --no-fail-fast        # the baseline test run, 3506 tests
cargo build --workspace --tests --timings           # per-unit times
cargo metadata --format-version 1 --locked --filter-platform aarch64-apple-darwin   # dev-dependency closure
```

## What the hack crate costs and what it buys

Two rounds. Round 2 ran when the machine was a little less busy.

| Test of | Hack | Packages built | Build s, round 1 | Build s, round 2 | Wall s, round 1 | Wall s, round 2 | Warm wall s |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `nvbase-jobs` | with | 80 | 41.2 | 26.9 | 45.0 | 33.2 | 1.9 / 0.6 |
| `nvbase-jobs` | without | 2 | 4.9 | 0.6 | 17.4 | 1.3 | 4.3 / 0.6 |
| `nvdata-esm` | with | 82 | 41.4 | 17.9 | 42.4 | 18.5 | 0.7 / 0.6 |
| `nvdata-esm` | without | 4 | 5.5 | 1.1 | 33.1 | 1.7 | 0.8 / 0.6 |
| `loot-core` | with | 104 | 43.7 | 22.7 | 45.1 | 23.7 | 2.6 / 0.9 |
| `loot-core` | without | 43 | 13.2 | 8.3 | 16.1 | 9.3 | 6.6 / 0.9 |

(The wall time of the "without" rows of round 1 includes minutes of waiting on the package cache
lock and a first lock-file resolution; round 2 is the fair figure.) The "wall" of a cold run with
the hack is 5 to 25 times that of a cold run without it for the small crates, and about 2.5 times
for `loot-core`, which has real dependencies of its own. A warm run costs the same either way.

The rebuild the hack is meant to avoid, in one target folder:

| Step | Hack | Packages built | Wall s, round 1 | Wall s, round 2 |
| --- | --- | --- | --- | --- |
| `nextest run -p loot-core --no-run` | with | 104 | 45.1 | 23.3 |
| then `nextest run --workspace --no-run` | with | 264 | 187.1 | 114.0 |
| `nextest run -p loot-core --no-run` | without | 43 | 12.3 | 10.8 |
| then `nextest run --workspace --no-run` | without | 345 | 152.4 | 149.8 |

Total, round 1: 232 s with, 165 s without. Total, round 2: 137 s with, 161 s without. The two
rounds disagree on the sign, so the time effect is within the noise of this machine. The package
counts say the same in a way that does not move: with the hack, the two commands build 368
packages together; without, 388. The hack saves 20 packages over the pair (and 81 in the second
step) and costs 61 packages in the first step.

A fourth run tried the cheapest partial remedy: `[final-excludes]` for the three archive
packages that few crates use (`rars`, `lzma-rust2`, `sevenz-rust2`). A cold test of `nvbase-jobs`
then builds 62 packages instead of 80 (`nvdata-esm` 64 instead of 82, `loot-core` 86 instead of
104), and `cargo hakari verify` fails (the excluded packages leave `cc` with two feature sets). The
other 90 or so packages of the hack are the common ones (`syn`, `serde_json`, `regex-automata`,
`zlib-rs` and so on), which most crates use anyway.

The slowest packages inside the hack (cold, summed unit times from `cargo build --timings`) are
`rars` 56 s, `syn` 43 s (two versions), `regex-automata` 14 s, `cc` 8 s and `lzma-rust2` 8 s. Only
`rars` and `lzma-rust2` have one or two users in the workspace.

## The whole test build

`cargo build --workspace --tests --timings` from nothing: 704 units, 158 s wall, 2303 s of summed
unit time, of which 236 units (954 s) are test targets.

The 10 test binaries that took longest to compile and link (unit time, seconds, lib unit tests
unless the target says otherwise):

| # | Seconds | Package |
| --- | --- | --- |
| 1 | 20.4 | `lodwright-gen` |
| 2 | 16.5 | `ttwright-api` |
| 3 | 14.2 | `loot-core` |
| 4 | 13.7 | `loot-api` |
| 5 | 12.1 | `nvmod-tools` |
| 6 | 11.0 | `nvmod-install` |
| 7 | 10.6 | `lodwright-contract` |
| 8 | 10.6 | `lodwright-core` |
| 9 | 10.3 | `lodwright-api` |
| 10 | 9.2 | `ttwright-media` |

The slowest non-test units are build-script runs (`directxtex` 43 s, `libsqlite3-sys` 24 s) and
`rars` 56 s, `rmcp` 28 s, `jsonschema` 24 s.

What nextest builds that `--tests` does not: the examples (`analyze_bsas`, `bench`,
`bench_rust_audio`, `synth_data`, from five crates). Nextest builds with `cargo test`, which builds
examples; it never runs them and never runs doctests.

## The 20 slowest tests

`cargo nextest run --workspace --no-fail-fast`: 3506 tests run, 3505 passed, 1 failed, 10 skipped,
in 121 s on the busy machine. The failure is the known one, under load.

| # | Seconds | Binary | Test |
| --- | --- | --- | --- |
| 1 | 66.3 | nvmod-cli::stage_incremental | `a_killed_run_is_undone_by_the_next_run_which_then_gives_the_new_tree` |
| 2 | 60.3 | nvmod-cli::stage_incremental | `a_failure_inside_a_run_leaves_the_old_tree_and_exit_4` |
| 3 | 60.3 | nvmod-cli::stage_incremental | `a_changed_winner_replaces_one_file_and_matches_a_full_build` |
| 4 | 59.8 | nvmod-cli::stage_incremental | `disabling_a_mod_removes_what_only_it_provided_and_empty_folders` |
| 5 | 58.7 | nvmod-cli::stage_incremental | `copy_mode_stays_incremental_and_a_change_of_mode_builds_everything_again` |
| 6 | 47.0 | nvmod-cli::stage_incremental | `a_stale_or_missing_manifest_builds_everything` |
| 7 | 34.5 | nvmod-cli::stage_incremental | `enabling_one_mod_changes_about_its_files_not_the_whole_tree` |
| 8 | 28.2 | nvmod-cli::baseline | `every_transcript_replays_against_the_build` |
| 9 | 26.2 | loot-api | `exe_version::tests::every_single_byte_flip_of_the_version_block_is_survived` |
| 10 | 24.3 | nvmod-downloads::library | `two_thousand_archives_list_quickly_without_hashing` (failed under load) |
| 11 | 15.8 | nvmod-cli::mods_life | `a_failing_step_puts_everything_back_and_exits_4` |
| 12 | 13.9 | nvmod-runner::no_command_elsewhere | `only_the_runner_crate_uses_process_command` |
| 13 | 12.3 | nvmod-cli::backup | `prune_keeps_the_newest_and_one_per_day` |
| 14 | 10.5 | nvmod-cli::verify | `no_nv_rs_is_reported_not_failed_and_the_plan_names_the_native_command` |
| 15 | 10.2 | lodwright-cli::memory_budget | `a_sixty_world_run_stays_under_its_memory_budget` |
| 16 | 10.1 | loot-api | `exe_version::tests::a_truncated_block_never_panics_or_hangs` |
| 17 | 10.1 | lodwright-cli::kill_resume | `a_killed_run_resumes_to_the_bytes_of_an_uninterrupted_run` |
| 18 | 10.0 | nvmod-cli::mod_groups | `an_injected_failure_puts_everything_back_and_exits_4` |
| 19 | 8.8 | nvmod-profile::apply | `applying_twice_changes_nothing_and_a_b_a_leaves_the_prefix_as_the_first_a` |
| 20 | 8.2 | nvmod-profile::apply | `local_settings_place_the_five_inis_and_off_puts_the_users_own_back` |

Five of the `stage_incremental` tests sit at 59 to 66 s, right at nextest's default 60 s "slow"
mark; they are slow under load (each runs the real CLI many times), not hung.

## Dev-dependencies that make a test build bigger

For each crate, the packages its test build pulls in beyond its normal build (the hack crate
left out of both, host platform only), and the dev-dependency that brings most of them. 15 of 72
crates pull 20 or more. `proptest` is the common cause, and the testkits bring it in too.

| Crate | Extra for tests | Normal build | Cause |
| --- | --- | --- | --- |
| `nvdiag-contract` | 75 | 20 | `jsonschema` 46, `proptest` 40 |
| `nvmod-pe` | 53 | 8 | `proptest` 42, `nvmod-testkit` 16 |
| `nvdata-loadorder` | 51 | 1 | `proptest` 49 |
| `nvmod-bsa` | 50 | 8 | `proptest` 42, `nvmod-testkit` 16 |
| `nvdata-vfs` | 50 | 1 | `proptest` 49, `tempfile` 9 |
| `nvmod-core` | 48 | 19 | `proptest` 40, `nvmod-testkit` 15 |
| `loot-cli` | 46 | 26 | `loot-testkit` 43 |
| `loot-api` | 46 | 25 | `loot-testkit` 43, `proptest` 42 |
| `nvmod-formats` | 45 | 35 | `proptest` 38, `nvmod-testkit` 12 |
| `nvmod-catalog` | 44 | 20 | `proptest` 33, `nvmod-testkit` 15 |
| `loot-core` | 43 | 19 | `loot-testkit` 43, `proptest` 42 |
| `nvdiag-core` | 40 | 21 | `proptest` 40 |
| `nvplay-contract` | 38 | 30 | `proptest` 38 |
| `ttwright-store` | 33 | 29 | `ttwright-testkit` 33 |
| `nvmod-install` | 24 | 97 | `proptest` 23 |

The numbers of one crate overlap (the second cause shares packages with the first). `loot-testkit`
and `ttwright-testkit` pull in `proptest` and a compression stack themselves. These costs are paid
once per target folder, not per crate, and the cache shares them; they are a reason to keep the
dev-dependency lists short, not a reason for a change here.

## Recommendation on hakari

**Keep as is for now; do not exclude anything.** The numbers do not support either side: the hack
adds about 80 packages to every cold single-crate test (+13 to +35 s, and about +30 s even when
mbx restores them from its cache) and takes about 80 packages (25 to 36 s) off the next
workspace-wide build in the same target folder, which nets out within the noise. The `[final-excludes]`
that were tried (the three archive packages) cut 18 packages and break `hakari verify`, so named
heavy exclusions do not pay either.

What the numbers cannot show is the case the hack was added for: separate CI runs of different
affected-only subsets sharing one cache, which needs the cache in CI (rollout steps 5 and 6 of
`docs/parallel-development.md`). Measure the cache hit rate with and without the hack when that
exists; if it does not rise, drop the hack (`cargo hakari disable`), which then saves the cold
cost of every crate and the regeneration step in every dependency change.
