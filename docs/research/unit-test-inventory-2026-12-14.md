<!-- SPDX-License-Identifier: GPL-3.0-only -->
# Unit test inventory, 2026-12-14

What the root workspace tests today, per crate and per family, and where unit tests are most missing.
Measured on the branch `test/game-data-lane` (base `main`, 3923 tests passed and 10 skipped before the
game-data lane was added). Nothing here changes a test.

## How it was measured

- **Source lines**: lines of `.rs` files under `src/` (test modules inside `src/` included).
- **Unit tests**: `#[test]` inside `src/`. **Integration tests**: `#[test]` in `tests/`. **Property tests**: `fn` inside
  `proptest!` blocks, in `src/` and `tests/`. **Fuzz targets**: files in `fuzz/*/fuzz_targets/` and
  `crates/*/fuzz/fuzz_targets/`, assigned to the crate whose path they name (a target that names several crates counts
  for each). Counted by a script that reads the files; it does not expand macros, so a test written by a macro counts once.
- **Line coverage**: one run of `cargo llvm-cov nextest --workspace --locked --no-fail-fast` (3972 tests passed, 10
  skipped, 140 s), without the game-data variables, so the lane tests skipped and the
  code of `nvdata_testkit::game_data` and `xtask game-data` that only runs in the lane shows as uncovered. Coverage is
  of the `src/` files of each crate; the whole workspace is **90.8%** of 147,674 lines. The engine workspace is not
  in this run.
- **Lowest-covered public functions**: from the line counts of the same run, for each `pub fn` outside a `#[cfg(test)]`
  tail and outside testkits, with at least four executable lines. A function with a covered line count of zero is run by
  no test of the workspace, though a test may still reach it through a path this method cannot see (a macro).

## Per family

| Family | Crates | Source lines | Unit tests | Integration tests | Property tests | Fuzz targets | Line coverage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| lodwright | 6 | 34799 | 517 | 231 | 0 | 10 | 94.8% |
| loot | 4 | 19500 | 411 | 199 | 58 | 9 | 96.8% |
| nvbase | 6 | 1091 | 24 | 0 | 3 | 0 | 94.2% |
| nvdata | 13 | 19815 | 310 | 205 | 44 | 22 | 95.4% |
| nvdev | 5 | 2871 | 46 | 14 | 0 | 0 | 90.5% |
| nvdiag | 4 | 2277 | 45 | 20 | 11 | 0 | 94.5% |
| nvmod | 21 | 44045 | 271 | 702 | 7 | 10 | 90.5% |
| nvplay | 4 | 1891 | 32 | 12 | 2 | 0 | 94.9% |
| nvsim | 1 | 652 | 10 | 3 | 0 | 0 | 91.4% |
| raul | 7 | 12798 | 125 | 63 | 0 | 0 | 73.6% |
| tally | 1 | 6572 | 59 | 185 | 0 | 0 | 95.7% |
| ttwright | 7 | 14506 | 109 | 62 | 0 | 4 | 68.8% |
| xtask | 1 | 13437 | 237 | 0 | 0 | 0 | 78.1% |

`xtask` is the tool crate of the workspace and counts as its own family. Headlines: `nvmod` has the most code (44,000
lines) and tests it mostly through its CLI (702 integration tests against 271 unit tests); `raul` (73.6%) and `ttwright`
(68.8%) are the least covered; `lodwright`, `ttwright` and `raul` have no property tests at all.

## Per crate

| Crate | Source lines | Unit | Integration | Property | Fuzz | Line coverage |
| --- | --- | --- | --- | --- | --- | --- |
| lodwright-api | 5133 | 60 | 67 | 0 | 0 | 91.2% |
| lodwright-cli | 2426 | 23 | 85 | 0 | 0 | 89.4% |
| lodwright-contract | 3582 | 55 | 14 | 0 | 0 | 97.5% |
| lodwright-core | 10622 | 225 | 3 | 0 | 7 | 98.2% |
| lodwright-gen | 11670 | 132 | 62 | 0 | 0 | 93.9% |
| lodwright-testkit | 1366 | 22 | 0 | 0 | 3 | 97.1% |
| loot-api | 7884 | 163 | 104 | 25 | 1 | 95.8% |
| loot-cli | 1408 | 31 | 57 | 0 | 0 | 96.1% |
| loot-core | 9873 | 217 | 38 | 33 | 8 | 97.7% |
| loot-testkit | 335 | 0 | 0 | 0 | 0 | 97.7% |
| nvbase-digest | 284 | 9 | 0 | 3 | 0 | 92.4% |
| nvbase-discover | 237 | 5 | 0 | 0 | 0 | 93.5% |
| nvbase-jobs | 300 | 5 | 0 | 0 | 0 | 100.0% |
| nvbase-paths | 113 | 3 | 0 | 0 | 0 | 87.8% |
| nvbase-process | 68 | 1 | 0 | 0 | 0 | 100.0% |
| nvbase-schema | 89 | 1 | 0 | 0 | 0 | 85.3% |
| nvdata-bsa | 3746 | 60 | 37 | 8 | 4 | 94.5% |
| nvdata-dds | 1522 | 17 | 31 | 0 | 2 | 93.0% |
| nvdata-esm | 1919 | 48 | 19 | 5 | 3 | 96.0% |
| nvdata-fos | 266 | 4 | 0 | 1 | 1 | 94.4% |
| nvdata-ini | 162 | 4 | 0 | 1 | 1 | 100.0% |
| nvdata-loadorder | 786 | 19 | 17 | 5 | 1 | 98.6% |
| nvdata-nif | 3517 | 34 | 23 | 0 | 1 | 95.8% |
| nvdata-pe | 1415 | 10 | 32 | 8 | 2 | 98.1% |
| nvdata-resolve | 1493 | 36 | 16 | 12 | 0 | 97.6% |
| nvdata-script | 614 | 11 | 3 | 0 | 1 | 93.6% |
| nvdata-testkit | 3036 | 43 | 0 | 0 | 3 | 93.8% |
| nvdata-text | 107 | 4 | 0 | 0 | 2 | 100.0% |
| nvdata-vfs | 1232 | 20 | 27 | 4 | 1 | 96.4% |
| nvdev-lab | 1871 | 29 | 9 | 0 | 0 | 90.1% |
| nvdev-lab-cli | 443 | 9 | 0 | 0 | 0 | 92.8% |
| nvdev-mcp | 243 | 4 | 0 | 0 | 0 | 81.0% |
| nvdev-systest | 8 | 0 | 5 | 0 | 0 | n/a |
| nvdev-testctl-proto | 306 | 4 | 0 | 0 | 0 | 100.0% |
| nvdiag-contract | 428 | 8 | 10 | 3 | 0 | 95.1% |
| nvdiag-core | 634 | 22 | 8 | 8 | 0 | 98.8% |
| nvdiag-log | 1185 | 14 | 2 | 0 | 0 | 92.3% |
| nvdiag-testkit | 30 | 1 | 0 | 0 | 0 | 100.0% |
| nvmod-api | 4883 | 7 | 147 | 0 | 0 | 88.5% |
| nvmod-backup | 1266 | 9 | 2 | 0 | 0 | 87.2% |
| nvmod-catalog | 940 | 17 | 0 | 1 | 1 | 98.5% |
| nvmod-cli | 7001 | 9 | 392 | 0 | 0 | 86.5% |
| nvmod-conflicts | 1118 | 5 | 0 | 0 | 0 | 98.2% |
| nvmod-core | 914 | 23 | 0 | 2 | 1 | 98.4% |
| nvmod-deploy | 1664 | 2 | 11 | 0 | 0 | 90.1% |
| nvmod-doctor | 1992 | 0 | 12 | 0 | 0 | 96.3% |
| nvmod-downloads | 944 | 3 | 12 | 0 | 0 | 92.2% |
| nvmod-install | 8249 | 49 | 41 | 1 | 3 | 92.3% |
| nvmod-instance | 1441 | 25 | 0 | 0 | 0 | 93.8% |
| nvmod-journal | 1401 | 9 | 30 | 0 | 0 | 91.7% |
| nvmod-mo2 | 1974 | 22 | 8 | 3 | 4 | 96.7% |
| nvmod-plan | 1638 | 15 | 1 | 0 | 0 | 85.5% |
| nvmod-plugins | 759 | 2 | 0 | 0 | 0 | 93.2% |
| nvmod-profile | 1582 | 8 | 16 | 0 | 0 | 85.7% |
| nvmod-runner | 694 | 9 | 3 | 0 | 0 | 91.7% |
| nvmod-saves | 842 | 0 | 9 | 0 | 0 | 85.4% |
| nvmod-sort | 647 | 9 | 0 | 0 | 0 | 97.6% |
| nvmod-testkit | 1512 | 3 | 0 | 0 | 0 | 79.6% |
| nvmod-tools | 2584 | 45 | 18 | 0 | 1 | 90.4% |
| nvplay-contract | 1164 | 25 | 5 | 2 | 0 | 97.0% |
| nvplay-install | 308 | 1 | 7 | 0 | 0 | 93.0% |
| nvplay-ownership | 114 | 2 | 0 | 0 | 0 | 100.0% |
| nvplay-testkit | 305 | 4 | 0 | 0 | 0 | 87.8% |
| nvsim-script | 652 | 10 | 3 | 0 | 0 | 91.4% |
| raul | 19 | 1 | 0 | 0 | 0 | 50.0% |
| raul-bench | 334 | 0 | 7 | 0 | 0 | 88.7% |
| raul-cli | 143 | 3 | 0 | 0 | 0 | 88.1% |
| raul-drivers | 9096 | 95 | 0 | 0 | 0 | 67.9% |
| raul-modlist | 1664 | 2 | 51 | 0 | 0 | 91.8% |
| raul-runner | 1530 | 24 | 5 | 0 | 0 | 87.0% |
| raul-testkit | 12 | 0 | 0 | 0 | 0 | n/a |
| tally | 6572 | 59 | 185 | 0 | 0 | 95.7% |
| ttwright-api | 7681 | 65 | 0 | 0 | 3 | 75.6% |
| ttwright-cli | 841 | 2 | 19 | 0 | 0 | 50.0% |
| ttwright-contract | 1178 | 14 | 0 | 0 | 0 | 100.0% |
| ttwright-core | 411 | 4 | 0 | 0 | 1 | 57.9% |
| ttwright-media | 3630 | 18 | 41 | 0 | 0 | 48.6% |
| ttwright-store | 220 | 0 | 2 | 0 | 0 | 81.5% |
| ttwright-testkit | 545 | 6 | 0 | 0 | 0 | 99.7% |
| xtask | 13437 | 237 | 0 | 0 | 0 | 78.1% |

## The ten public functions with the lowest coverage, per family

### lodwright

| Function | Covered lines |
| --- | --- |
| `lodwright-api` `shipped.rs` `patch` | 0 of 21 |
| `lodwright-api` `shipped.rs` `mean` | 0 of 18 |
| `lodwright-api` `load.rs` `select_worlds` | 13 of 27 |
| `lodwright-api` `staging.rs` `finish_manifest` | 5 of 9 |
| `lodwright-cli` `generate.rs` `read_request` | 7 of 11 |
| `lodwright-api` `landmarks.rs` `check_landmarks` | 40 of 58 |
| `lodwright-api` `staging.rs` `swap` | 17 of 24 |
| `lodwright-cli` `landmarks.rs` `command` | 51 of 71 |
| `lodwright-gen` `verify.rs` `compare_folders` | 50 of 68 |
| `lodwright-api` `budget.rs` `resident_mib` | 3 of 4 |

### loot

| Function | Covered lines |
| --- | --- |
| `loot-api` `archives.rs` `read_archive` | 0 of 10 |
| `loot-core` `check.rs` `label` | 0 of 10 |
| `loot-api` `api.rs` `label` | 0 of 8 |
| `loot-api` `api.rs` `order_only` | 0 of 6 |
| `loot-api` `api.rs` `label` | 0 of 5 |
| `loot-api` `api.rs` `with_mode` | 0 of 4 |
| `loot-api` `api.rs` `with_skip_checksums` | 0 of 4 |
| `loot-api` `api.rs` `with_skip_archives` | 0 of 4 |
| `loot-api` `api.rs` `with_skip_executable_versions` | 0 of 4 |
| `loot-api` `api.rs` `with_threads` | 0 of 4 |

### nvbase

| Function | Covered lines |
| --- | --- |
| `nvbase-discover` `lib.rs` `emit` | 0 of 8 |
| `nvbase-discover` `lib.rs` `modules` | 21 of 21 |
| `nvbase-paths` `lib.rs` `parse` | 16 of 16 |
| `nvbase-discover` `lib.rs` `data_files` | 14 of 14 |
| `nvbase-digest` `lib.rs` `of_reader` | 13 of 13 |
| `nvbase-jobs` `budget.rs` `take` | 13 of 13 |
| `nvbase-discover` `lib.rs` `is_module_name` | 7 of 7 |
| `nvbase-jobs` `budget.rs` `new` | 7 of 7 |
| `nvbase-jobs` `budget.rs` `holder` | 7 of 7 |
| `nvbase-jobs` `budget.rs` `keep` | 7 of 7 |

### nvdata

| Function | Covered lines |
| --- | --- |
| `nvdata-bsa` `installer_archive/builder.rs` `with_types_from_name` | 0 of 19 |
| `nvdata-bsa` `installer_archive/builder.rs` `with_version` | 0 of 7 |
| `nvdata-dds` `dds.rs` `four_cc` | 0 of 7 |
| `nvdata-bsa` `installer_archive/builder.rs` `with_types` | 0 of 4 |
| `nvdata-bsa` `installer_archive/builder.rs` `build` | 11 of 14 |
| `nvdata-bsa` `installer_archive/streaming_builder.rs` `build` | 59 of 74 |
| `nvdata-bsa` `file.rs` `read_file` | 6 of 7 |
| `nvdata-fos` `savegame.rs` `read_header` | 6 of 7 |
| `nvdata-script` `catalogue.rs` `builtin` | 6 of 7 |
| `nvdata-dds` `dds.rs` `encode_with_threads` | 32 of 37 |

### nvdev

| Function | Covered lines |
| --- | --- |
| `nvdev-lab` `request.rs` `about` | 0 of 7 |
| `nvdev-lab` `store.rs` `run` | 12 of 14 |
| `nvdev-lab` `store.rs` `runs` | 19 of 22 |
| `nvdev-lab` `redact.rs` `home` | 13 of 15 |
| `nvdev-lab` `sandbox.rs` `resolve` | 13 of 15 |
| `nvdev-lab` `store.rs` `open` | 14 of 16 |
| `nvdev-lab` `sandbox.rs` `write` | 8 of 9 |
| `nvdev-lab` `store.rs` `start_run` | 21 of 23 |
| `nvdev-lab` `lab.rs` `fixture_generate` | 45 of 46 |
| `nvdev-lab` `lab.rs` `engine_check` | 57 of 58 |

### nvdiag

| Function | Covered lines |
| --- | --- |
| `nvdiag-log` `state.rs` `state_dir` | 15 of 19 |
| `nvdiag-log` `layer.rs` `write_line` | 4 of 5 |
| `nvdiag-log` `lib.rs` `capped_stderr` | 5 of 6 |
| `nvdiag-log` `redact.rs` `with_home` | 7 of 8 |
| `nvdiag-log` `state.rs` `prune` | 24 of 25 |
| `nvdiag-log` `session.rs` `start` | 38 of 38 |
| `nvdiag-core` `benchmark.rs` `compare` | 30 of 30 |
| `nvdiag-core` `stability.rs` `classify` | 24 of 24 |
| `nvdiag-core` `bundle.rs` `check` | 20 of 20 |
| `nvdiag-log` `redact.rs` `with_folder` | 14 of 14 |

### nvmod

| Function | Covered lines |
| --- | --- |
| `nvmod-tools` `runner.rs` `call_negotiated` | 0 of 37 |
| `nvmod-profile` `txn.rs` `remove_empty_dir` | 0 of 9 |
| `nvmod-install` `saved.rs` `open_saved` | 0 of 7 |
| `nvmod-profile` `target.rs` `new` | 0 of 7 |
| `nvmod-tools` `acquire.rs` `exit_code` | 0 of 6 |
| `nvmod-api` `loadorder.rs` `label` | 0 of 5 |
| `nvmod-runner` `runner.rs` `with_env` | 0 of 4 |
| `nvmod-backup` `lib.rs` `read_manifest` | 8 of 19 |
| `nvmod-profile` `target.rs` `from_prefix` | 17 of 32 |
| `nvmod-plan` `lock.rs` `pid_alive` | 7 of 13 |

### nvplay

| Function | Covered lines |
| --- | --- |
| `nvplay-install` `manifest.rs` `of_folder` | 19 of 25 |
| `nvplay-install` `manifest.rs` `verify` | 26 of 27 |
| `nvplay-contract` `plan.rs` `problems` | 37 of 38 |
| `nvplay-contract` `plan.rs` `compute_digest` | 25 of 25 |
| `nvplay-ownership` `lib.rs` `validate` | 16 of 16 |
| `nvplay-contract` `describe.rs` `check_overrides` | 13 of 13 |
| `nvplay-contract` `describe.rs` `problems` | 12 of 12 |
| `nvplay-contract` `events.rs` `parse_line` | 11 of 11 |
| `nvplay-install` `manifest.rs` `file_digest` | 11 of 11 |
| `nvplay-contract` `describe.rs` `new` | 10 of 10 |

### nvsim

| Function | Covered lines |
| --- | --- |
| `nvsim-script` `table.rs` `problems` | 17 of 17 |
| `nvsim-script` `table.rs` `call` | 12 of 12 |
| `nvsim-script` `table.rs` `call_opcode` | 12 of 12 |
| `nvsim-script` `table.rs` `new` | 8 of 8 |
| `nvsim-script` `table.rs` `register` | 8 of 8 |
| `nvsim-script` `value.rs` `ty` | 7 of 7 |
| `nvsim-script` `value.rs` `as_int` | 5 of 5 |

### raul

| Function | Covered lines |
| --- | --- |
| `raul-drivers` `lod.rs` `plan` | 0 of 76 |
| `raul-drivers` `lod/mods.rs` `generated_mods` | 0 of 35 |
| `raul-runner` `program.rs` `start_program` | 0 of 33 |
| `raul-drivers` `lod/settings.rs` `document` | 0 of 28 |
| `raul-runner` `program.rs` `start_logged` | 0 of 21 |
| `raul-drivers` `lod/far_shapes.rs` `rules_for_load_order` | 0 of 16 |
| `raul-drivers` `addons.rs` `apply_list` | 0 of 15 |
| `raul-drivers` `lod.rs` `settings_warnings` | 0 of 14 |
| `raul-drivers` `lod.rs` `check_request` | 0 of 14 |
| `raul-drivers` `lod/generate.rs` `finished` | 0 of 12 |

### tally

| Function | Covered lines |
| --- | --- |
| `tally` `idsgen.rs` `build` | 0 of 12 |
| `tally` `idsgen.rs` `list_keys` | 0 of 8 |
| `tally` `doc.rs` `word` | 4 of 8 |
| `tally` `refs.rs` `raw_url` | 4 of 7 |
| `tally` `catalogue.rs` `package` | 4 of 6 |
| `tally` `idsgen.rs` `read_catalogue` | 9 of 13 |
| `tally` `state.rs` `as_str` | 9 of 12 |
| `tally` `refs.rs` `fetch` | 60 of 71 |
| `tally` `report.rs` `extents` | 18 of 21 |
| `tally` `catalogue.rs` `parse_list` | 21 of 23 |

### ttwright

| Function | Covered lines |
| --- | --- |
| `ttwright-media` `processing/asset/processor.rs` `process_assets_streaming` | 0 of 304 |
| `ttwright-media` `processing/asset/processor.rs` `process_assets` | 0 of 92 |
| `ttwright-media` `processing/asset/processor.rs` `process_assets_with_callback` | 0 of 87 |
| `ttwright-api` `services/archive/bsa/writer.rs` `write_all` | 0 of 53 |
| `ttwright-cli` `commands.rs` `run_verify` | 0 of 48 |
| `ttwright-api` `services/archive/bsa/extract.rs` `extract_batch` | 0 of 44 |
| `ttwright-api` `services/archive/bsa/writer.rs` `write_all_with_callback` | 0 of 38 |
| `ttwright-api` `services/stats.rs` `print_summary` | 0 of 29 |
| `ttwright-media` `runtime/memory_monitor.rs` `start` | 0 of 24 |
| `ttwright-media` `runtime/memory_monitor.rs` `stop` | 0 of 21 |

### xtask

| Function | Covered lines |
| --- | --- |
| `xtask` `lint.rs` `run` | 0 of 86 |
| `xtask` `fuzz_replay.rs` `replay` | 0 of 55 |
| `xtask` `game_data.rs` `run` | 0 of 50 |
| `xtask` `meta.rs` `load` | 0 of 48 |
| `xtask` `claim_scope.rs` `run` | 0 of 43 |
| `xtask` `guard/mod.rs` `run` | 0 of 43 |
| `xtask` `deps.rs` `run` | 0 of 38 |
| `xtask` `affected.rs` `run` | 0 of 35 |
| `xtask` `sync_workspace.rs` `run` | 0 of 32 |
| `xtask` `check.rs` `run` | 0 of 29 |


## The twenty places where unit tests are most missing

Ranked by how much code no test runs, and by what a defect there would cost. Each says what to test. None of these
tests is written here.

1. **`ttwright-media` asset processor** (`processing/asset/processor.rs`, `process_assets_streaming` 304 lines, `process_assets`, `process_assets_with_callback`: 670 of 977 lines unrun). Split the per-asset decision (skip, resize, convert, fail) from the loop; test each decision with a generated texture, and the callback order and the error of one asset that must not stop the others.
2. **`raul-drivers` LOD generation** (`lod/generate.rs`, 501 lines, none run; `lod.rs::plan` 76 lines; `check_request`, `settings_warnings`). Test `plan` and `check_request` on generated requests (no worlds, an unknown world, a missing master), and the generation steps through a fake runner behind a seam.
3. **`raul-drivers` Tale of Two Wastelands driver and add-ons** (`ttw/driver.rs` 349 lines unrun, `addons.rs` `apply_list`). Test the ordering and error paths of a run with a fake installer and a generated add-on list.
4. **`ttwright-api` game detection** (`services/install/game_detector.rs`, 295 of 366 lines unrun). Test detection over generated folder trees: both games, one, none, a renamed executable, a folder with the wrong case.
5. **`ttwright-api` archive writer and extractor** (`services/archive/bsa/writer.rs` `write_all`, `write_all_with_callback`; `extract.rs` `extract_batch`: 235 lines unrun). Round trip a generated file set through the writer and every reader of `nvdata-bsa`; test the callback and the error of one unreadable file.
6. **`ttwright-cli` commands** (`commands.rs` 202 of 261 lines unrun, `run_verify` 48 lines). Test each command's output and exit code on generated inputs, and the argument errors.
7. **`ttwright-media` audio** (`processing/audio.rs`, 205 of 708 lines unrun; `runtime/memory_monitor.rs` `start`, `stop`). Test the conversion decisions on generated samples (rate, channels, silence) and the monitor with a fake clock and a fake memory reading.
8. **`raul-runner` program start** (`program.rs` `start_program`, `start_logged`: 54 lines unrun). Test the argument and environment building and the log capture with a fake process seam, including a program that exits at once.
9. **`xtask` rule entry points** (`lint::run` 86 lines, `fuzz_replay::replay`, `meta::load`, `claim_scope::run`, `guard::run`, `deps::run`, `affected::run`, `sync_workspace::run`: none run). Split each `run` into a pure function of a file tree and test every rule with a generated tree that breaks it and one that does not.
10. **`xtask` agent, ledger, upstream, catalogue and fuzz tasks** (`agent.rs` 163, `ledger.rs` 132, `upstream/mod.rs` 127, `catalogue.rs` 104, `fuzz.rs` 103 lines unrun). Test the error paths: a missing file, a bad ledger row, an unknown source, a failing child.
11. **`nvmod-tools` negotiated call** (`runner.rs::call_negotiated`, 37 lines unrun; `acquire.rs::exit_code`). Test the negotiation with a fake child that agrees, refuses, hangs up and answers in the wrong format.
12. **`nvmod-profile` and `nvmod-install` error paths** (`txn.rs::remove_empty_dir`, `target.rs::new`, `saved.rs::open_saved`; `nvmod-saves` and `nvmod-doctor` have no unit tests at all). Test each with a folder that cannot be read, a half-written transaction and a missing saved file.
13. **`nvmod-cli` and `nvmod-api` units** (9 and 7 unit tests against 392 and 147 integration tests; `loadorder.rs::label`). Test argument parsing and output formatting as units, so that a break shows without a whole run of the program.
14. **`lodwright-api` shipped patches** (`shipped.rs` `patch` 21 lines and `mean` 18 lines: no test; `load.rs::select_worlds` 13 of 27; `staging.rs::finish_manifest`). Test `mean` and `patch` on generated height data, the selection on a list with no worlds, and a manifest that fails to finish.
15. **`loot-api` options and archive reading** (`archives.rs::read_archive`, every `with_*` option of `api.rs`, `check.rs::label`: none run). Test that each option changes the result it names (threads, skipped checks, mode) and that `read_archive` returns what the directory readers return.
16. **Property tests for `lodwright`, `ttwright` and `raul`** (zero of them). Round trips of the formats and plans these families write (`parse(write(x)) == x`) and "never panics on any bytes" for every parser.
17. **`nvdata-bsa` installer builder** (`installer_archive/builder.rs` `with_types_from_name` 19 lines, `with_version`, `with_types`: none run; `nvdata-dds` `four_cc`). Test the type flags the builder derives from an archive name and the four-character code of every DDS format.
18. **`tally` ids generator and references** (`idsgen.rs` `build` and `list_keys`; `refs.rs` `raw_url`, `fetch`). Test the generated source for a catalogue with an alias and a retired id, and the URL of each reference kind.
19. **`nvdiag-log` state and redaction** (`state.rs::state_dir`, `layer.rs::write_line`, `redact.rs::with_home`; `nvdev-lab` `request.rs::about`). Test the state folder when the home is unset, a line longer than the cap, and a path that holds the home as a prefix of another name.
20. **The game-data lane's own helper in the lane's absence** (`nvdata_testkit::game_data::found`, `finish`, `report_dir`: run only with a game install). Test `finish` against a generated tree and a tempdir report folder, so that the helper that gates readers is covered without the game.


## nvmod after the unit test pass

Unit-only line coverage is `cargo llvm-cov nextest -p <crate> --locked --lib`; file lines include the test code in the
file. Two crates of the family are done; the others are unchanged and still hold the baseline numbers above.

| Crate | Unit tests before / after | Integration before / after | System (black box, `nvmod-cli`) | Unit-only coverage before / after |
|---|---|---|---|---|
| `nvmod-saves` | 0 / 111 | 9 / 8 | 6 / 6 | 0.0% / 93.9% (`os.rs`, the one edge file, 101 lines, is the whole gap) |
| `nvmod-doctor` | 0 / 125 | 12 / 12 | in `nvmod-cli` | 0.0% / 82.4% (the gap is the file and PE reads in `base.rs`, `game.rs`, `order.rs`, and `lib.rs::run`) |

Also changed: `nvbase-paths` 17 to 27 unit tests plus 2 property tests (the strict relative-path guard), `nvbase-files`
81 to 93 (`remove_dir`, `read_prefix`, `remove_tree`, folder rename in `MemFs`).

Logic separated from effects:

- `nvmod-saves`: every operation is a function of a `FileSystem` and a small `Env` (safe point, game check); the public
  API is built over the real environment in `os.rs`.
- `nvmod-doctor`: each verdict is a function of values (`exe_findings`, `extender_finding`, `capabilities_state`,
  `master_findings`, `loot_finding`, `times_finding`, `requirement_findings`, `base_masters_finding`, `ini_findings`,
  `shadowed_sources`, `findings` of the profile); the mod DLL count runs on `Walk` over `FileSystem`.

Shared modules: the relative-path guard of `nvmod-install` and `nvmod-backup` lives once in `nvbase-paths`
(`RelPath::parse_strict`, `RelPath::is_clean`); `nvmod-saves` copies go through `nvbase-files::Atomic`.

Behaviour changes: backup manifests refuse control characters and Windows device names in a path; saves are copied
through `Atomic` (temp file `<file>.<unique>.tmp`); a restore walks in name order; a file named just `.dll` is no longer
counted as a DLL by the doctor. A bug found by a property test and fixed: a save named like a device (`nul.fos`) was
backed up and then could not be restored; the backup now refuses it before it writes anything.

Higher levels: `nvmod-saves` integration 9 to 8 (one test whose assertion a unit test carries was deleted; four reduced
to the join). `nvmod-doctor` integration tests are kept: each one joins the real files to the verdicts.

Not done in this pass: `nvmod-cli`, `nvmod-install`, `nvmod-api`, `nvmod-deploy`, `nvmod-profile`, `nvmod-backup`,
`nvmod-plan`, `nvmod-downloads`, `nvmod-conflicts`, `nvmod-plugins`, in that order of lines unrun. No `nvbase-time` or
`nvbase-jobs` extension was made.


## nvmod after the second unit test pass

Same method as above: unit-only line coverage is `cargo llvm-cov nextest -p <crate> --locked --lib`, lines of the
crate's own `src/` files, test code in those files included. Before is `main` before the pass.

| Crate | Unit before / after | Integration before / after | System (`nvmod-cli`, unchanged) | Unit-only coverage before / after |
|---|---|---|---|---|
| `nvmod-deploy` | 2 / 146 | 11 / 7 | `stage.rs` 20, `stage_incremental.rs` 7 | 2.7% / 96.3% |
| `nvmod-profile` | 8 / 73 | 16 / 1 | `profile_apply.rs` 8, `profile_ops.rs` 17 | 22.1% / 95.8% |
| `nvmod-backup` | 10 / 72 | 2 / 2 | `backup.rs` 10 | 22.5% / 97.0% |
| `nvbase-time` (new) | 0 / 28 (7 property) | 0 / 0 | none | none / 99.6% |

Shared module: `nvbase-time` holds a `Clock` trait (`SystemClock`, `EnvClock`, the fake `FixedClock`) and the civil date
arithmetic that was in `nvmod-backup` (`days_from_civil`, `civil_from_days`, `format_utc`, `parse_utc`, `day_of`). The
only file that reads the system clock or the environment is `system.rs`. `nvmod-backup` is the one site switched; the
backup, deploy and profile crates now write their state files through `nvbase-files::Atomic` (manifest, `settings.ini`,
pin file).

Behaviour changes: the three writes above use a unique temporary name, a flush and a rename instead of a fixed
temporary name or a plain write; a snapshot id that names a day that does not exist in its month (`20230231T...`) is
refused instead of read as the next month. Eight hand mutations of `nvbase-time` were run: seven were caught by the
first run, one (hour 24 accepted) was not and has a test now (`a_date_or_time_that_does_not_exist_is_refused`).

Higher levels: `nvmod-deploy` integration 11 to 7 (four tests whose assertions the unit tests of `lib.rs` carry were
deleted); `nvmod-profile` integration 16 to 1 (fifteen golden tests moved unchanged into `src/golden.rs`, the one
that remains joins apply and finish); the `nvmod-cli` tests are untouched.

Unit-only coverage of the crates not yet done, with the lines unrun, in the order to take them:

| Rank | Crate | Unit tests | Unit-only coverage | Lines unrun |
|---|---|---|---|---|
| 1 | `nvmod-cli` | 10 | 4.8% | 4316 |
| 2 | `nvmod-install` | 51 | 42.3% | 3108 |
| 3 | `nvmod-api` | 5 | 3.7% | 2198 |
| 4 | `nvmod-plan` | 15 | 40.4% | 598 |
| 5 | `nvmod-doctor` (the gap after the first pass: file and PE reads, `lib.rs::run`) | 125 | 82.4% | 539 |
| 6 | `nvmod-downloads` | 3 | 8.7% | 491 |
| 7 | `nvmod-conflicts` | 5 | 28.0% | 489 |
| 8 | `nvmod-plugins` | 2 | 16.0% | 395 |

The three biggest are the ones with the most integration tests (392, 41 and 147) and the least in-process logic apart
from effects; they need the split of decisions from effects before unit tests pay off. `nvmod-plan`, `-downloads`,
`-conflicts` and `-plugins` are small enough to do by the pattern of this pass without a split.
