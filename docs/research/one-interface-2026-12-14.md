# One interface: inventory and plan for the single `raul`

Date: 2026-12-14. Branch `docs/one-raul-inventory`, base `main` at `fdde45c`. Status: research for
[ADR 0056](../adr/0056-one-interface-raul.md) (Accepted). Nothing in this note is carried out; no code was changed.

ADR 0056 makes `raul` the only program for users. Its commands, Raul's window and one tool server (`raul mcp`) become faces of
one job registry. `nvmod`, `loot-rs`, `ttwright`, `lodwright` and `nvdev-mcp` stop being programs, `raul-legacy` is retired area by
area, and `cargo xtask` takes in `tally` and the lab's command line. This note answers the owner's request for an inventory of
what exists and a plan for the move: what each program does, where the same action sits in more than one place, what a job
looks like today, how the window and the tool server reach jobs, which contracts survive, what the program tests need, what
the dependency rules say, and then a proposal for the registry, the command tree and the order of the work.

## 1. How this was measured

- **Programs and help.** All programs of the root workspace were built (`cargo build -p raul -p raul-cli-legacy -p nvmod-cli
  -p loot-cli -p ttwright-cli -p lodwright-cli -p nvdev-lab-cli -p nvdev-mcp -p tally`) and run with `--help` at every level.
  `cargo xtask --help` was read for the repository's own commands. The engine program `nvengine` is in the other workspace
  and is out of scope.
- **Command tables** (section 3) were made by a script that reads each program's help text: the command path and the options
  come from the help; the entry point (file and line), what the command calls and its tests were added by reading the code, and
  the script stops when a command named in its table is not in the help. Lines are of this base commit. A "command" is one
  usage form of the help text that names a different action; a form that only differs by an option is the same command.
- **Counts of tests** are `#[test]` attributes, counted by a script: in `src/` (unit), in `tests/` (integration), and, of those,
  in files that start the built program (`CARGO_BIN_EXE_*`). A test written by a macro counts once. "Program tests" below is this
  last count and is an upper bound: a file that starts the program may also hold a test that does not.
- **Lines** are lines of `.rs` files (`src/` and, where said, `tests/`); golden files are in the test line counts and inflate
  them (the nvmod command line has about 21,000 lines of tests, most of them transcripts).
- **Not measured:** build time and binary size of a `raul` that links everything (section 11.7 says when to measure), and no
  other project's code was read. Where this note says what is "common" in Rust projects, it means the documented use of the
  libraries this workspace already has, not a survey.

## 2. The programs today

Ten programs are built from the root workspace. Seven of them are named by the ADR; `lab`, `tally` and `xtask` are the other three.

| Program | Crate (lines in `src/`; `tests/`) | Parser | Help | `--json` | Exit codes | Role in manifest |
| --- | --- | --- | --- | --- | --- | --- |
| `raul` | [`raul`](../../crates/raul/) (19; 108) over [`raul-cli`](../../crates/raul-cli/) (143) | clap derive | per command | none | 0 ok, 1 not available or none found, 2 usage | app over driver |
| `raul-legacy` | [`raul-cli-legacy`](../../crates/raul-cli-legacy/) (17,178; 8,614) | by hand, per module | one page for all its commands; `<command> --help` prints that page | per command | nvmod's (below); `scene` off prints exit 4 | app |
| `nvmod` | [`nvmod-cli`](../../crates/nvmod-cli/) (7,030; 21,224) | by hand (`args.rs`, 98 lines) | one page | per command | 0 ok, 1 found a problem it was asked to fail on, 2 refused before a change, 3 verification failed, 4 a step failed and was rolled back (also SIGTERM), 5 usage | app |
| `loot-rs` | [`loot-cli`](../../crates/loot-cli/) (1,445; 5,286) | by hand | one page | `--json` | 0 no hard violation, 1 a hard violation, 2 bad arguments or unreadable input | app |
| `ttwright` | [`ttwright-cli`](../../crates/ttwright-cli/) (875; 615) | clap derive | per command | `--json` on `install`, `verify --dest`, `contracts` | 0 success, 1 failed, 2 usage, 3 unsupported, 4 cancelled | app |
| `lodwright` | [`lodwright-cli`](../../crates/lodwright-cli/) (2,431; 5,122) | by hand (`options.rs`) | one page | `--json` or `--format json` | 0 ok, 1 failed, 2 usage, 3 unsupported; `verify`: 0 clean, 1 findings, 3 unreadable folder | app |
| `lab` | [`nvdev-lab-cli`](../../crates/nvdev-lab-cli/) (443; 89) | clap derive | per command | global `--json` | 0, 1 | support |
| `nvdev-mcp` | [`nvdev-mcp`](../../crates/nvdev-mcp/) (243; 0) | clap derive (3 options) | per option | tools return structs | stdio server | support |
| `tally` | [`tally`](../../crates/tally/) (6,572; 3,108) | by hand (`cli.rs`) | one page | per command | 0 ok, 1 findings, 2 error or usage | app |
| `xtask` | [`xtask`](../../xtask/) | clap derive | per command | none | 0, 1 | support |

Five programs parse by hand, each with its own helper; five use clap. `raul-legacy` is nvmod's command line plus its own: its
`run` routes a word that is one of its 25 own names (and `sort`, `run`, `init`, which it wraps) to its own module and every
other word to `nvmod_cli::run` in the same process, renaming the program in the text (`program_name.rs`). The old window's seam, `raul-ui-service`, links `raul-cli-legacy`.
`nvmod-cli` links nothing of `raul`; `nvmod-cli` has `loot-cli` as a dev-dependency only (one differential test).

## 3. Every command of every program

Each table: command forms, their options (from the help), where the command starts (file and line), what it calls, whether the
form takes `--json`, and its tests. "`nvmod-api` `x::y`" is a job of the family's `-api` crate (section 5); "direct" means the
command calls family crates and not an `-api` job. Option lists are cut at ten; `+n` is the rest.

### nvmod (`nvmod`, crate `nvmod-cli`)

| Commands | Options | Entry / call | Calls | `--json` | Tests |
|---|---|---|---|---|---|
| `pe` | - | `pe.rs:23` | `nvdata-pe` direct | all | none of its own |
| `catalog` | - | `catalog.rs:82` | `nvmod-catalog`, `nvmod-tools` direct | all | builtin 18 (shared) |
| `init` | `--base` `--instance` | `init.rs:34` | `nvmod-api` `init::create` | none | base 19, base_masters 6 (shared) |
| `stage` | `--instance` `--profile` `--copy` `--full` | `stage.rs:32` | `nvmod-api` `stage::stage` | all | stage 20, stage_incremental 7 |
| `import-mo2` | `--mo2` `--instance` `--base` `--profile` `--copy` | `import.rs:15` | `nvmod-api` `import_mo2::import` | all | import_mo2 12 |
| `install` | `--instance` `--profile` `--name` `--dry-run` `--answers` `--interactive` `--on-conflict` `--after` `--position` | `install_mod.rs:267` | `nvmod-api` `install::install` | all | install 25, archives 9, fomod_interactive 6 |
| `mods reinstall\|reconfigure` | `--instance` `--profile` `--archive` `--dry-run` | `install_mod.rs:377` | `nvmod-api` `install::reinstall`, `reconfigure` | all | install 25 (shared) |
| `rollback` | `--instance` | `install_mod.rs:414` | `nvmod-api` `install::rollback` | all | install 25 (shared) |
| `sort` | `--instance` `--profile` `--masterlist` `--fetch-masterlist` `--mode` `--apply` | `sort.rs:378` | `nvmod-api` `loadorder::sort`, `sort_apply::keep_order` | all | sort 23, sort_requirements 5, masterlist 5, loot_sort 2 |
| `mods list` | `--instance` `--profile` `--category` | `mods.rs:171` | `nvmod-api` `mods::list`, `mods::change` | all | mods 9, mods_disable_plugins 8 |
| `mods enable\|disable`, `mods reorder` | `--instance` `--profile` `--dry-run` `--top` `--bottom` `--before` `--after` `--position` | `mods.rs:219` | `nvmod-api` `mods::change` | all | mods 9, mods_disable_plugins 8 (shared) |
| `mods remove\|rename\|create\|clone\|hide\|unhide\|note` | `--instance` `--dry-run` | `mods_life.rs:9` | `nvmod-install` `mods` direct (the `nvmod-api` `mods::remove`, `separator` are not used here) | all | mods_life 17, mod_groups 19 |
| `mods separator add`, `mods separator rename`, `mods separator remove`, `mods separator move` | `--top` `--bottom` `--before` `--after` `--instance` `--profile` `--dry-run` `--all-profiles` | `mods_life.rs:152` | `nvmod-install` `mods` direct | all | mod_groups 19 (shared) |
| `mods unlisted` | `--instance` `--profile` | `mods_life.rs:344` | `nvmod-api` `mods::unlisted` | all | mod_groups 19 (shared) |
| `mods adopt` | `--enabled` `--top` `--bottom` `--before` `--after` `--position` `--instance` `--profile` `--dry-run` | `mods_life.rs:152` | `nvmod-install` direct (`nvmod-api` `mods::adopt` exists, used by the old Toolbox only) | all | mod_groups 19 (shared) |
| `downloads list` | `--instance` `--downloads` `--unmatched` `--hash` | `downloads.rs:133` | `nvmod-api` `downloads::list` | all | downloads 5 |
| `downloads show` | `--instance` `--downloads` `--hash` | `downloads.rs:193` | `nvmod-api` `downloads::show` | all | downloads 5 (shared) |
| `downloads install` | `--instance` `--downloads` `--profile` `--name` `--dry-run` `--answers` `--max-extract-bytes` `--max-extract-entries` `--max-extract-entry-bytes` | `downloads.rs:331` | `nvmod-api` `downloads::install` | all | downloads 5 (shared) |
| `downloads hide\|unhide\|forget` | `--instance` `--downloads` `--dry-run` | `downloads.rs:390` | `nvmod-api` `downloads::change` | all | downloads 5 (shared) |
| `conflicts` | `--instance` `--profile` `--mod` `--archives` | `conflicts.rs:16` | `nvmod-api` `conflicts::report` | all | conflicts 13 |
| `tree` | `--instance` `--profile` `--path` | `conflicts.rs:147` | `nvmod-api` `tree::show` | all | conflicts 13 (shared) |
| `backup create\|list\|prune` | `--instance` `--profile` `--with-saves` `--keep` `--days` `--dry-run` | `backup.rs:87` | `nvmod-api` `backup::create`, `list`, `prune` | all | backup 10 |
| `backup restore` | `--instance` `--profile` | `backup.rs:144` | `nvmod-api` `backup::restore` | all | backup 10 (shared) |
| `sweep` | `--to` `--protect` `--instance` `--profile` `--dry-run` | `overwrite.rs:65` | `nvmod-backup`, `nvmod-install` direct | all | sweep 10 |
| `overwrite list` | `--to` `--instance` `--profile` `--dry-run` | `overwrite.rs:65` | `nvmod-backup`, `nvmod-install` direct | all | overwrite 9 |
| `plugins list` | `--instance` `--profile` | `plugins.rs:194` | `nvmod-api` `plugins::list` | all | plugins 18 |
| `plugins enable`, `plugins disable`, `plugins move`, `plugins lock` | `--with-masters` `--instance` `--profile` `--dry-run` `--top` `--bottom` `--before` `--after` | `plugins.rs:217` | `nvmod-api` `plugins::change` | some | plugins 18 (shared) |
| `doctor`, `doctor` | `--base` `--fail-on` `--instance` `--profile` `--game` `--masterlist` `--catalog` | `doctor.rs:69` | `nvmod-api` `doctor::check` | all | base 19, base_masters 6, builtin 18 |
| `profile create` | `--instance` `--name` | `profile.rs:38` | `nvmod-api` `profile::create` | none | profile_ops 17 (shared) |
| `profile list` | `--instance` | `profile_ops.rs:6` | `nvmod-api` `profile_ops::list`, `change` | all | profile_ops 17 |
| `profile copy` | `--instance` `--with-saves` `--dry-run` | `profile_ops.rs:216` | `nvmod-api` `profile_ops::change` | all | profile_ops 17 (shared) |
| `profile rename`, `profile delete`, `profile select`, `profile set` | `--instance` `--dry-run` `--profile` | `profile_ops.rs:216` | `nvmod-api` `profile_ops::change`, `select`, `set` | all | profile_ops 17 (shared) |
| `profile apply` | `--instance` `--profile` `--prefix` `--dry-run` | `profile_apply.rs:89` | `nvmod-profile` direct | all | profile_apply 8 |
| `profile finish` | `--instance` `--prefix` `--dry-run` | `profile_apply.rs:93` | `nvmod-profile` direct | all | profile_apply 8 (shared) |
| `saves list\|backup\|check\|checksum` | `--instance` `--profile` `--prefix` | `saves.rs:76` | `nvmod-api` `saves::list`, `check`, `checksum`, `backup` | all | saves 6 |
| `saves restore` | `--instance` `--profile` `--prefix` | `saves.rs:242` | `nvmod-api` `saves::restore` | all | saves 6 (shared) |
| `saves transfer` | `--instance` `--prefix` `--force` | `saves.rs:286` | `nvmod-api` `saves::transfer` | all | saves 6 (shared) |
| `trash`, `trash clean`, `trash empty` | `--instance` `--keep` `--days` `--dry-run` | `trash.rs:135` | `nvmod-api` `trash::pass` | all | trash 12 |
| `target` | `--instance` | `target.rs:38` | `nvmod-api` `target::set` | none | none of its own |
| `verify` | `--instance` `--profile` `--masterlist` `--catalog` `--proton` `--fail-on` | `verify.rs:94` | `nvmod-api` `verify::verify` | all | verify 10, baseline 6 |
| `nvse-usage` | `--instance` `--profile` `--jip-table` `--nvse-names` `--plugin-names` | `nvse_usage.rs:302` | `nvmod-instance`, `nvmod-tools` direct | all | nvse_usage 7 |
| `tools list\|verify`, `tools contracts`, `tools fetch`, `tools trust`, `tools run` | `--lock` `--store` `--instance` `--gh` `--curl` `--sha256` | `tools.rs:422` | `nvmod-tools` direct | some | tools 14 |
| `exec list\|add\|edit\|remove\|import` | `--instance` | `exec.rs:126` | `nvmod-plan` direct | none | none of its own |
| `run` | `--instance` `--profile` `--proton` `--dry-run` `--wait` `--restage` `--no-stage` `--no-profile` | `run.rs:108` | `nvmod-api` `run::plan`, then `nvmod-deploy`, `nvmod-plan` direct | all | run 13 |

### raul-legacy (`raul-legacy`, crate `raul-cli-legacy`): its own commands

| Commands | Options | Entry | Calls | `--json` | Tests |
|---|---|---|---|---|---|
| `version` | `--version` | `version.rs:7` | `raul-core` `build_info` | all | unit 2 |
| `space` | `--folder` | `space.rs:8` | `raul-core` `space` | all | none |
| `detect` | `--folder` | `detect.rs:28` | `raul-core` `detect` | all | unit 2 |
| `bench`, `bench compare` | `--quick` `--out` `--threshold` | `bench.rs:10` | `raul-bench` (seeded; uses testkits) | none | none |
| `scene run`, `scene compare`, `scene soak`, `scene sweep`, `stability`, `scene places` | `--places` `--instance` `--profile` `--variant` `--only` `--out` `--resolution` `--grids` `--quick` `--noise` +2 | `lib.rs:396` `lib.rs:400` | off: needs the engine's scene library | none | scene 18 (off) |
| `bench game` | `--suite` `--baseline` `--save-baseline` `--instance` `--profile` | `bench.rs:10` | off: needs the engine's scene library | none | scene 18 (off) |
| `update check`, `update status`, `update download`, `update install`, `update rollback`, `update self-check`, `update auto` | `--tag` `--allow-older` `--expect` | `update.rs:36` | `raul-core` `update`, `selfupdate` | all | update_flow 6, unit 7 |
| `config list\|get\|set\|unset` | - | `config.rs:87` | `raul-core` `config` | all | config 12 |
| `setup`, `setup --resume`, `setup --restart` | `--base` `--instance` `--masterlist` `--import-mo2` `--mod` `--fallout3` `--package` `--profile` `--skip-nv-rs` `--resume` +2 | `setup.rs:53` | `raul-core` `setup` (the pipeline) | all | setup 4 |
| `ttw` | `--instance` `--profile` `--fallout3` `--newvegas` `--package` `--dry-run` `--resume` | `ttw.rs:208` | `raul-drivers` `ttw` in process, then `ttwright-api` `install` | all | ttw 17 |
| `lod plan`, `lod generate`, `lod mods`, `lod estimate`, `lod masters` | `--instance` `--profile` `--world` `--allow-in-repo` `--dry-run` `--timeout-secs` | `lod.rs:86` | `raul-drivers` `lod` in process, `nvmod-api`, then `lodwright-api` `generate` | all | lod 9, lod_generate 35, lod_stop 3 |
| `lod settings show`, `lod settings set`, `lod settings unset`, `lod settings reset`, `lod settings undo` | `--instance` `--profile` `--dry-run` | `lod_settings.rs:52` | `raul-drivers` `lod::settings`, `nvmod-api` | all | lod_settings 11 |
| `stable record\|show\|revert` | `--instance` `--profile` | `stable.rs:45` | `raul-core` `stable_point` | all | stable 5 |
| `engine status\|channel\|update\|rollback\|remove` | `--check` `--to` `--instance` | `engine.rs:24` | `raul-core` `engine` | all | unit 13 |
| `loot rules update\|status` | `--instance` | `loot.rs:69` | `raul-core` `pinned`, `loot-core` | all | unit 8 |
| `versions list\|save\|update\|discard\|revert\|delete` | `--instance` `--profile` | `versions.rs:61` | `raul-core` `versions` (uses `nvmod-api` `backup`) | all | versions 7 |
| `addons list`, `addons apply` | `--instance` `--profile` `--dry-run` | `addons.rs:54` | `raul-drivers` `addons` | all | addons 7 |
| `modlist list`, `modlist show`, `modlist plan`, `modlist masters`, `modlist export` | `--instance` `--profile` `--id` `--name` `--target` `-o` `--notes` | `modlist.rs:94` | `raul-modlist`, `nvmod-sort`, `nvmod-install` | all | modlist 22, modlist_export 3 |
| `modlist fetch`, `modlist watch` | `--open` `--all` `--limit` `--instance` `--profile` `--downloads` `--also` `--install` `--once` `--fetch` +1 | `modlist_watch.rs:48` | `raul-modlist`, `raul-core`, `nvbase-jobs` | some | unit 0 of its own |
| `modlist fill` | `--instance` `--profile` `--downloads` `--only` `--no-install` `--dry-run` | `modlist_fill.rs:435` | `raul-core` (Nexus), `raul-modlist`, `nvbase-jobs` | all | modlist_fill 11, unit 29 |
| `modlist nexus` | `--save` `--all-enabled` | `modlist_nexus.rs:84` | `raul-core` `nexus`, `raul-modlist` | all | unit 5 |
| `modlist choices` | `--instance` `--profile` `--downloads` `--check` `--mod` `--set` `--clear` `--reinstall` | `modlist_choices.rs:401` | `raul-modlist`, `nvmod-api`, `nvmod-install` | all | modlist_fomod 7 |
| `modlist install` | `--instance` `--profile` `--downloads` `--dry-run` `--no-sort` `--masterlist` | `modlist_install.rs:133` | `nvmod-api` (9 calls), `raul-modlist` | all | modlist_install 14 |
| `modlist enable` | `--off` `--instance` `--profile` | `modlist_groups.rs:39` | `nvmod-api` `mods::separator`, `change` | all | unit 2 |
| `nexus key set\|clear\|status` | `--file` | `nexus.rs:31` | `raul-core` `nexus::key`, `nvbase-keys` | all | unit 8 |
| `display show\|set` | `--resolution` `--window` `--vsync` `--frame-rate` `--instance` `--profile` | `display.rs:189` | `raul-core` `display`, `game_ini` | all | display 2 |
| `game show\|set` | `--values` `--all-profiles` `--instance` `--profile` | `game.rs:205` | `raul-core` `game_settings`, `game_ini` | all | game 7 |
| `support-bundle` | `--instance` `--hide-names` `--out` `--apply` | `support_bundle.rs:289` | `nvmod-api`, `raul-core` | all | unit 7 |
| `report bug` | `-o` `--hide-names` | `support_bundle.rs:270` | `nvmod-api`, `raul-core` | all | unit 7 (shared) |
| `run` | `--stop` `--instance` `--profile` | `play.rs:195` | `raul-runner`, `nvmod-plan` | all | run 3, unit 10 |


The nvmod table has 86 command paths (61 usage forms in the help). The `raul-legacy` table has 81 own command paths of which 9
(`scene …`, `stability`, `bench game …`) are compiled out because the engine's scene library is not in this repository, plus every
nvmod command through the pass-through. `raul-legacy init`, `sort` and `run` wrap nvmod's command: `init` refuses a base folder
that is not the game, `sort` stages first and fetches the masterlist through `raul-core` instead of nvmod's own
`--fetch-masterlist`, and `run` starts the game as the program's own play mode, with the add-ons check first.

### loot-rs (`loot-rs`, crate `loot-cli`)

| Commands | Options | Entry / call | Calls | `--json` | Tests |
| --- | --- | --- | --- | --- | --- |
| `sort` | `--masterlist` `--prelude` `--userlist` `--language` `--plugins` `--data` `--game-dir` `--extra-data` `--strict-groups` `--mode` | `cli.rs:233` | `loot-api` `api::sort_with`; output by hand in `render.rs` (499 lines, no serde) | yes | cli 18, cli_errors 29, golden 2, golden_app 3, golden_sort 2, limits 1, no_print 1, serde 2; unit 33 |
| `check` | the same | `cli.rs:195` | `loot-core` `check::run_with_languages` direct | yes | as above |
| `contracts` | `--json` | `cli.rs:298` | `loot-cli` `render::contracts_json` (over `loot-api` `contracts`) | yes | as above |

### lodwright (`lodwright`, crate `lodwright-cli`)

| Commands | Options | Entry / call | Calls | `--json` | Tests |
| --- | --- | --- | --- | --- | --- |
| `generate` (two forms: data and plugins, or `--request FILE`) | `--data` `--plugin` `--load-order` `--out` `--world` `--threads` `--terrain-only` `--no-land-textures` `--no-water` `--no-trees` +6 | `lib.rs:215`, `generate.rs:71` | `lodwright-api` `generate` (a job) | yes | cli 19, request 7, events 5, kill_resume 2, memory_budget 1 |
| `plan` | `--data` `--plugin` `--load-order` `--world` `--format` `--schema-version` `--blocks` | `lib.rs:175`, `commands.rs:257` | `lodwright-core` `terrain::plan_world` direct | yes | world_commands 19 (in process) |
| `verify` | `--reference` `--water-iou` `--height-tolerance` `--known-differences` `--allow-in-repo` | `lib.rs:328` | `lodwright-gen` `verify_folder`, `compare_*` direct | yes | verify_reports 4, world_commands 19 |
| `landmarks` | `--request` `--landmarks` `--output` `--baseline` `--write-baseline` `--allowed-drop` | `landmarks.rs:20` | `lodwright-api` `landmarks::check_landmarks` (not a job: no progress, no cancel) | yes | landmarks 3 |
| `doctor <data-folder>` | none | `lib.rs:978` | prints nothing taken from the folder | no | unit 4 |
| `schema`, `contracts`, `defaults`, `bands` | `--schema-version` `--json` | `lib.rs:234`, `lib.rs:129`, `lib.rs:131`, `lib.rs:281` | `lodwright-contract`; `lodwright-api` `request_defaults` | yes | contract_cli 17, bands 3 |
| `probe <nif\|dds\|settings\|dtl>` | `--format` `--allow-in-repo` | `probe.rs:125` | `lodwright-core` `probe` direct | yes | probe 6 |
| `heightmap` | `--data` `--plugin` `--load-order` `--world` `--out` `--level` `--allow-in-repo` | `lib.rs:189`, `commands.rs:352` | `lodwright-core` direct | no (writes a `.pgm`) | world_commands (shared) |

### ttwright (`ttwright`, crate `ttwright-cli`)

| Commands | Options | Entry / call | Calls | `--json` | Tests |
| --- | --- | --- | --- | --- | --- |
| `install` | `--mpi` `--fo3` `--fnv` `--oblivion` `--location` `--dest` `--dry-run` `--resume` `--json` `--events` +3 | `main.rs:287`, `main.rs:342` | `ttwright-api` `api::install` (a job; the program passes `ttwright-media`'s `Media` as the seam) | yes | cli 25 (all commands), unit 2 |
| `verify` (game copies, or `--dest` for an unfinished install) | `--fo3` `--fnv` `--oblivion` `--dest` | `commands.rs:161`, `commands.rs:227` | `--dest`: `ttwright-api` `api::verify_destination`; games: `services` of `ttwright-api` | `--dest` only | cli (shared) |
| `inspect` | `--mpi` `--location` `--verbose` | `commands.rs:42` | `ttwright-api` `app::inspect_manifest` | no | cli (shared) |
| `extract` | `--mpi` `--output` | `commands.rs:14` | `ttwright-api` `services::MpiExtractor` | no | cli (shared) |
| `detect` | none | `commands.rs:251` | `ttwright-api` `services::GameDetection` | no | cli (shared) |
| `logs` | `--count` | `commands.rs:365` | `ttwright-media` `Logger`; the log folder is next to the executable | no | cli (shared) |
| `contracts`, `schema` | `--json`, `--schema-version` | `main.rs:185`, `main.rs:193` | `ttwright-contract` | yes | cli (shared) |

### lab (`lab`, crate `nvdev-lab-cli`) and the tool server (`nvdev-mcp`)

| Command / tool | Options | Entry | Calls | `--json` | Tests |
| --- | --- | --- | --- | --- | --- |
| `lab status`, tool `status` | global `--store` `--engine` | `lib.rs:147` | `nvdev-lab` `Lab::status` | global | program 5, unit 9 |
| `lab runs list`, tool `runs_list` | | | `Lab::runs_list` | | |
| `lab fixture generate <name>`, tool `fixture_generate` | `--master` (repeat), flags for master and record count | | `Lab::fixture_generate` | | |
| `lab engine check`, tool `engine_check` | | | `Lab::engine_check` | | |
| `nvdev-mcp` (the server) | `--store` `--engine` `--destination remote\|local` | `main.rs` | `rmcp` over stdio; `LabServer` in `lib.rs` | n/a | unit 4 |

### tally (`tally`, crate `tally`)

| Commands | Options | Calls | Tests |
| --- | --- | --- | --- |
| `check`, `report`, `refs check`, `refs fetch`, `ingest`, `ids` (two forms), `doc` | `--root` `--catalogue` and per command (`--base`, `--results`, `--ratchet`, `--format`, `--junit`, `--libtest`, `--out`, `--check`) | `tally::cli::run` over `check`, `report`, `refs`, `import`, `idsgen`, `doc` modules (`cli.rs:104` to `cli.rs:351`); `main.rs` is 11 lines | unit 78, integration 188 (in process) |

Seven commands; the crate is a library with a thin `main.rs`, and `cargo xtask catalogue check` and the workflows `pr.yml` and
`pages.yml` start it as a program (`cargo run --package tally`).

### raul (`raul`, crate `raul-cli`)

| Commands | Options | Calls | Tests |
| --- | --- | --- | --- |
| `play [--profile]`, `doctor` | | print `not available yet`, exit 1 (`lib.rs:91`) | unit 3, program 7 |
| `game find --path` (repeat) | `--path` required | `nvplay-install` `FolderLocator` (`lib.rs:57`); exit 0 when an install is found, else 1 | unit 3 and systest 1 |

### xtask (`cargo xtask`)

23 commands: `guard`, `check`, `lint`, `deps`, `sync-workspace`, `areas`, `codeowners`, `affected`, `title`, `lock-diff`,
`claim-scope`, `upstream`, `ledger`, `specs`, `hook`, `agents`, `agent`, `dev`, `fuzz`, `catalogue`, `game-data`, `features`,
`synth`. Three of them start other programs of this inventory: `catalogue` (`tally`, and `ttwright contracts --json` for the
catalogue's evidence file, `catalogue.rs:46`), `synth` (the `synth` example of `nvdev-synth`) and `game-data` (`cargo nextest`).
`xtask` links no family crate; its manifest names only `anyhow`, `clap`, `globset`, `serde`, `serde_json` and `toml`.

### Totals

| | Command paths |
| --- | --- |
| `nvmod` 86, `raul-legacy` own 81 (9 compiled out), `loot-rs` 3, `lodwright` 11, `ttwright` 8, `lab` 4, `nvdev-mcp` tools 4, `tally` 7, `raul` 3, `xtask` 23 | **230** |
| of which family programs and Raul (`nvmod`, `raul-legacy`, `loot-rs`, `lodwright`, `ttwright`): call an `-api` crate as their main call (50, 4, 1, 3 and 2) | 60 |
| of which call family crates or `raul-core`, `raul-drivers`, `raul-modlist` directly: **bypass `-api`** | 129 of 189 |

The 129 split as: `nvmod` 36 (`pe`, `catalog`, the 13 mod-folder verbs of `mods_life.rs` except `unlisted`, `sweep`, 5 `overwrite`,
`profile apply` and `finish`, `nvse-usage`, 6 `tools`, 5 `exec`, and `run`, which calls `run::plan` and then `nvmod-deploy` and
`nvmod-plan` itself), `raul-legacy` own 77 (all but `ttw`, `lod generate`, `modlist install` and `modlist enable`, whose main call
is an `-api` job), `loot-rs` 2, `lodwright` 8, `ttwright` 6. Size of the `nvmod` modules that bypass `-api`: `pe` 167, `catalog` 165,
`mods_life` 377, `overwrite` 255, `profile_apply` 106, `nvse_usage` 431, `tools` 460, `exec` 219, `run` 347: 2,527 lines. The
`raul-legacy` modules sit on `raul-core` (21,975 lines), `raul-drivers` (11,491), `raul-modlist` (4,561) and `raul-runner` (1,702),
which no `-api` crate fronts: there is no `raul-api`.

## 4. The same action in more than one place

Fourteen groups. "Routes" are the ways a person, the window or a test can reach the same library function today.

| # | Action | Routes | How they differ |
| --- | --- | --- | --- |
| 1 | Sort the Load order | `loot-rs sort` and `check`; `nvmod sort`; `raul-legacy sort` (wraps `nvmod sort`); `raul-legacy modlist install` (sorts when the list says `plugins = loot`); `raul-legacy setup --sort`; the window's `Service::sort` and `direct::sort` | `loot-rs` takes files (`--plugins`, `--data`, a required `--masterlist`) and writes nothing; `nvmod` takes an Instance, adds `--apply`, `--keep-order` and `--fetch-masterlist`, writes `plugins.txt` and `loadorder.txt`; `raul-legacy sort` stages first and fetches the masterlist through `raul-core` and ignores nvmod's source options (`--lock`, `--store`, `--gh`, `--curl`, `--retry-delay-ms`); exit 1 is "a hard violation" in `loot-rs` and "a problem it was asked to fail on" in `nvmod`; JSON is written by hand in `loot-rs` and by serde in `nvmod` |
| 2 | Find the game | `raul game find --path`; `raul-legacy detect [--folder]`; `ttwright detect`; `nvmod doctor --base`; `raul-legacy init --base` (refusal) | three finders (`nvplay-install` `FolderLocator`, `raul-core` `detect`, `ttwright-api` `GameDetection`); `raul game find` needs `--path` and does not look in store libraries, `detect` scans Steam, GOG and Epic and has `--json`, `ttwright detect` finds the three games TTW needs and prints text only |
| 3 | Check what is wrong | `nvmod doctor`; `raul-legacy doctor` (pass-through); `raul doctor` (stub); `nvmod verify`; `lodwright doctor <folder>`; `ttwright verify`; the Doctor part of `support-bundle` | `doctor` fails on `--fail-on <severity>` with exit 1, `verify` with exit 3; `lodwright doctor` only says the folder exists; `ttwright verify` checks game copies or, with `--dest`, an unfinished install |
| 4 | Install a TTW package | `ttwright install`; `raul-legacy ttw`; the window's `ttw_install` | both reach `ttwright-api` `api::install`; options differ (`--mpi --fo3 --fnv --oblivion --location --dest` against `--instance --profile --fallout3 --newvegas --package`, whose defaults come from `raul config`); output is the `ttwright-result` document with events on stderr against `raul-events` lines and `raul-ttw-result`; exit 0, 1, 3, 4 against nvmod's set |
| 5 | Generate LOD | `lodwright generate`; `raul-legacy lod generate`; the window's `lod_generate` | both reach `lodwright-api` `generate`; `lodwright` takes a data folder, plugins and `--out` (or `--request FILE`), `--threads`, `--events FILE\|-`; `raul-legacy` takes an Instance and Profile, builds the request from the Profile's `raul-lod.toml` and keeps the result as a Mod, has `--timeout-secs`, streams `raul-events` |
| 6 | Look at the LOD plan | `lodwright plan`; `raul-legacy lod plan`; `lod estimate` | the same word, two meanings: `lodwright plan` prints blocks per level, vertices and triangles; `lod plan` prints the request a run would send; `lod estimate` prints size and time of the former |
| 7 | Go back | `nvmod rollback`; `nvmod backup create\|restore`; `raul-legacy versions save\|revert\|discard`; `raul-legacy stable record\|revert`; `raul-legacy lod settings undo`; `nvmod trash` | four stores (journal, backups, saved versions, one-level settings file); `versions` is built on `nvmod-api` `backup` through `raul-core`; each has its own words for "undo" |
| 8 | Start the game or a tool | `nvmod run`; `raul-legacy run` (own play mode, add-ons check); `raul play` (stub); `nvengine play` (engine) | `raul-legacy run` expects the full Raul program to link the engine, which plan 8.2 forbids; `run --stop` writes the stop file |
| 9 | Make, change and remove Mod folders | `nvmod mods remove\|rename\|create\|clone\|hide\|unhide\|note\|separator\|category\|adopt` (direct to `nvmod-install`); `nvmod-api` `mods::remove`, `separator`, `adopt` (used by `raul-legacy modlist` and the window) | two call paths with the same checks (the game or Mod Organizer running, plugins other Mods need) written twice; the command line does not use the `-api` job |
| 10 | Fetch the masterlist | `nvmod sort --fetch-masterlist`; `raul-legacy sort --fetch-masterlist`; `raul-legacy loot rules update\|status`; `nvmod tools fetch loot-masterlist-falloutnv` | two pinning mechanisms (`nvmod-tools` with `tools.lock.toml`, `raul-core` `pinned`), both check SHA-256; `loot rules update` also says how many messages are new |
| 11 | Make an Instance | `nvmod init`; `raul-legacy init`; `nvmod import-mo2`; `raul-legacy setup [--import-mo2]`; the window's `init`, `import_mo2` and `setup` | `setup` is the only one that also installs Mods, sorts, and keeps a journal that `--resume` and `--restart` read |
| 12 | Print a schema or the contracts a build speaks | `loot-rs contracts`; `lodwright contracts\|schema\|defaults`; `ttwright contracts\|schema`; `nvmod tools contracts` | seven commands, four spellings; `nvmod tools contracts` prints what `nvmod` reads of the tools, the others what the tool writes |
| 13 | Fetch, check and install a program or data file | `nvmod tools fetch\|trust\|run` (`nvmod-tools`); `raul-legacy engine update`, `update download\|install` (`raul-core` `engine`, `selfupdate`) | two checked-download paths with their own pins, trust and rollback rules |
| 14 | The same word, another action | `game` (`raul game find` against `raul-legacy game show\|set`, the INI settings); `verify` (install, game copies, LOD folder); `run`; `target`; `report` | a user cannot tell from the word which action runs |

Other differences that every move has to settle: the program's `--version` text (one per program, `raul-legacy version --json` for
the Toolbox), where help is found (one page per program for the hand parsers, per command for clap), `--json` (present in
`nvmod`, `loot-rs`, `lodwright`, `ttwright`, `lab` and most of `raul-legacy`; absent in `raul`), and where progress goes
(`lodwright --events FILE|-`, `ttwright --events`, `raul-legacy --json` streams `raul-events`; `nvmod` passes `NoProgress` to
every job).

## 5. The job shape today

Four families have an `-api` crate with jobs. All four are role `service`. Each defines the shape for itself.

| | `nvmod-api` | `ttwright-api` | `lodwright-api` | `loot-api` |
| --- | --- | --- | --- | --- |
| Jobs | 44 functions in 21 modules | 1: `api::install` (plus the plain `verify_destination`) | 1: `generate` (plus plain `load_plugins`, `check_landmarks`, `compare`) | 1: `api::sort_with` (and `sort`) |
| Shape | `fn(&Request, &mut dyn Progress, &CancelToken) -> Result<Outcome<Output>, JobError>` | `fn(&InstallJob, &dyn AssetMedia, &mut dyn Progress, &CancelToken) -> Result<InstallOutput, Error>` | `fn(&GenerateRequest, &mut dyn Progress, &CancelToken) -> Result<GenerateOutcome, Error>` | `fn(&[PluginSlot], &Masterlist, Option<&Userlist>, &Path, &SortOptions) -> Result<SortOutput, SortError>`; progress and cancel are fields of the options |
| Request | struct, serde both ways (75 `Deserialize` derives); `JsonSchema` only in `profile_ops.rs` | struct, serde, `#[serde(default)]` | wraps `lodwright_contract::Request`, serde, `JsonSchema` | builder `SortOptions`, not serialisable |
| Progress | `Event { step, label, done, total }`; trait `Progress`, closures, `NoProgress` | `Event` of `ttwright-contract` (started, phase, progress, warning, finished) | `ProgressEvent` with `Step` names and label keys, a run tracker for time left | `Progress { stage, done, total }` through `ProgressHook(Arc<dyn Fn>)`, counts only |
| Cancel | own `CancelToken(Arc<AtomicBool>)` (SeqCst); `scope()` joins `nvbase-jobs::cancel` so SIGINT and SIGTERM stop it; `to_loot()` | own `CancelToken` in `app/cancel.rs` | own `CancelToken` (Relaxed) | own `CancelToken`, built from the same `Arc<AtomicBool>` |
| Outcome | `Done(T)` or `Cancelled` | `Done { result }` or `Cancelled { .. }`, a journal kept for `resume` | `Done { result }` or `Cancelled { .. }`, a checkpoint kept | `Cancelled` is an error variant |
| Error | `JobError { kind: Refused, Corrupt, Failed, Internal; job; summary }`, `copy_text()` | `Error` with `ErrorCode` (about twenty codes), each with an exit code and a status | `Error { code: &'static str, summary, detail }` | `SortError`, `MasterlistError` (enums) |
| Output serialises | yes (`Serialize`) | yes (`ResultDoc`, JSON Schema) | yes (`ResultDoc`) | by `api_serde` behind a feature, or by hand in `loot-cli` |
| Seams passed in | none | `AssetMedia` (the media adapter `ttwright-media`) | none | none |

Nothing else is shared. `nvbase-jobs` holds the plan's "uniform job shape" (`Progress { done, total }`, `Outcome<T, E>` with
`Completed`, `Cancelled`, `Failed`) and no crate uses its `Progress` or `Outcome`; only its `cancel` and `budget` modules are
used, by 12 crates. There are four `CancelToken` types and four progress types for the same idea.

Outside the four families, Raul's own jobs have no `-api` crate. `raul-core` (seeded, 21,975 lines) holds the setup pipeline with
its journal, versions, the stable point, the engine channel, self-update, the pinned masterlist, configuration, display and
game INI settings; `raul-drivers` (seeded) holds the LOD and TTW drivers (run in process through `lodwright-api` and
`ttwright-api`: `lod/inproc.rs`, `ttw/inproc.rs`), the add-ons and the `raul-events` stream; `raul-modlist` (service) holds Mod
lists. They report through their own event types and a `Stop` flag. `nvdev-lab` has four methods returning `Result<T,
LabError>`: no progress, no cancel; a run is a stored record with a `run_id`.

The commands that bypass an `-api` job are listed in section 3 (129 of 189). The ones that call another crate where an `-api` job
for the same action exists are the nine `mods_life.rs` verbs (`nvmod-api` has `mods::remove`, `separator`, `adopt`), `profile
apply` and `finish` (no `-api` job), and `sweep` and `overwrite` (no `-api` job).

## 6. The window's seam

`raul-ui-service` (seeded, 15,655 lines; 160 unit and 134 integration tests) sits between the screens of `raul-ui-model`
(24,974 lines, no input or output) and the command line. Its doc comment says what it is: `CliService` runs the `raul` command line in
this process and reads its `--json`; `FakeService` answers from a script.

| Piece | What it is | Size |
| --- | --- | --- |
| `Service` trait (`service.rs`) | 17 typed methods, each `fn x(&self, &Request) -> Result<Report, ServiceError>`: `import_mo2`, `install_mod`, `ttw`, `doctor`, `sort`, `verify`, `set_target`, `tools_list`, `tools_verify`, `rollback`, `mods_change`, `conflicts`, `tree`, `plugins_list`, `setup`, `update_check`, `profile_create` | 1,317 |
| `Action` (`registry.rs`) | 34 variants, each named after the `raul` command it drives, with `coverage` over the 16 screens of `Screen`; a parity test (13 tests) checks the table against the real help | 1,272 |
| `direct.rs` | 28 typed constructors of a `DirectJob` (a request and a closure): 15 call an `nvmod-api` job, 9 call a `raul-legacy` function (`version`, `detect`, `lod_read`, `lod_settings`, `display`, `game`, `stable`, `update`, `config`), the others are `ttw_install`, `lod_generate`, `setup`, `install_request` | 1,672 |
| `jobs.rs`, `exec.rs`, `inproc.rs`, `cli_parts.rs` | `JobSpec` as an argument vector; the `Exec` seam that runs the legacy command line in process; the builders of those argument vectors | 747, 220, 495, 420 |
| `dto.rs`, `fake.rs` | the report types read back from `--json`; the scripted fake | 551, 731 |
| `JobTable`, `JobEvent`, `Outcome` (`raul-ui-model/src/job.rs`) | `Started { op, writes, cancellable }`, `Progress { seq, phase, done, total }`, `Log`, `Finished` with seven outcomes (`Completed`, `DryRun`, `RolledBack`, `KeptPartial`, `Refused`, `Failed`, `Cancelled`) | |

`run_direct` runs a job on a worker thread, holds the Instance lock around a job that writes (`raul_core::instance_lock`, the file
`nvmod` and the launcher use), turns a panic into an internal error, and maps an `nvmod-api` `JobError` to the exit class of its
kind (`refused` 2, `corrupt` 3, `failed` 4). So the window already treats a job as a request, progress, cancel and outcome; what it
lacks is one call. Adding one job today touches an `Action` variant and its coverage, a `Service` method with two implementations
(`CliService`, `FakeService`), an argument builder in `cli_parts.rs`, a DTO in `dto.rs`, and, for a typed job, a constructor in
`direct.rs`. The fields of `JobEvent::Started` (`op`, `writes`, `cancellable`) are the fields a job description would hold, so the
window's table can be fed from the registry unchanged.

## 7. The tool server today

`nvdev-mcp` (243 lines) is a thin `rmcp` server (`ServerHandler` with `tool_router`, stdio only). It has four tools, one per request of
`nvdev-lab`: `status`, `runs_list`, `fixture_generate` and `engine_check`. Requests are typed (`FixtureGenerate { name, masters,
master_flag, record_count }`, `serde` and `JsonSchema`, `deny_unknown_fields`); `RequestKind::ALL` names and describes them, and a unit test
compares that list with the server's tools. Results go through `Classified::shareable(..).release(Destination)`: with `--destination
remote` (the default) only shareable results leave; `local` is for a development session. Errors map `LabError::Invalid` to
`invalid_params`. There are no profiles, no `job_id`, no progress or cancel, no resources and no prompts; plan section 14 lists about
thirty lab tools and the first phase.

What a player tool set would need, beyond the lab's:

- **The same specs.** A tool's input schema from the job's request type, its output schema from the outcome type, annotations
  (`readOnlyHint`, `destructiveHint`) from the job's effect. `rmcp` 3.12 (the source in the local cargo cache) lists tools from data:
  `ServerHandler::list_tools` and `call_tool`, `Tool { name, description, input_schema, output_schema, annotations }`, and the
  handler hooks `on_cancelled` and `on_progress`. The `#[tool]` macros the lab server uses are optional.
- **Handles, not paths, for the Instance.** The lab says "tools take ids, never paths". A player's Instances are named in
  `raul config`; a tool takes an Instance name and a Profile name and the server resolves them. Paths that a player must give
  (an archive to install) come from the downloads folder by file name.
- **A rule for writes.** About 45 of the jobs are read-only (`doctor`, `verify`, `mods list`, `plugins list`, `conflicts`, `tree`,
  `profile list`, `saves list`, `backup list`, `downloads list`, `sort` without `--apply`, `lod estimate`, `modlist plan`, `config get`,
  `game find`, `engine status`, `update check`, and similar). The writes are reversible by `undo`, but removal, deletion and
  `trash empty` are not; plan 14.3 already uses elicitation for such confirmations and refuses when no person is present.
- **Long jobs.** LOD generation and TTW installs take minutes to hours. Each client starts its own stdio server, so a job either runs
  in that process with progress notifications and cancellation, or is detached with a `job_id` as plan 14.3 describes for the lab.
- **The Instance lock.** The window and the command line already exclude each other with a file lock; the server takes the same one.
- **Output limits and redaction** (plan 14.5): home folder as `~`, no game file bytes, no Nexus key, text under 10,000 tokens.
  Anything that reads a secret from standard input (`nexus key set`) is not a tool.
- **Never print on standard output** from job code: the stdio server speaks the protocol there. `loot-cli` has a test for this
  (`no_print.rs`); the registry needs one for every job.

## 8. Contracts

Four contract crates and some loose schemas. "Both sides one program" is what ADR 0056 point 7 turns into in-process types.

| Contract | Schemas | Written by | Read by | Fate |
| --- | --- | --- | --- | --- |
| `nvplay-contract` | `description`, `event`, `launch-plan` | `nvengine` (describe, events), Raul (plan) | `nvengine`, `nvplay-install`, `nvdev-lab` (`engine_check`) | **keep**: another program reads them (3) |
| `nvdiag-contract` | `benchmark-report`, `stability-report`, `support-bundle-manifest` | `nvdiag-core` | nobody in the repository yet; files for maintainers and CI | **keep**: files (3) |
| `lodwright-contract` | `manifest` | `lodwright generate` (written into the output folder) | the next `generate` run ("a second run does nothing") | **keep**: on disk |
| | `request` | people and scripts (`--request FILE`), `raul-legacy lod` in process | `lodwright generate`, `landmarks` | **keep** if the file form stays (decision 8), else a type |
| | `events`, `result`, `plan`, `verify`, `bands`, `defaults` | `lodwright` | `raul-drivers` (events, result, in process), `nvmod-tools` (pinned copies), tests, CI | **drop as separate schemas**: become the type of the job's outcome and event (6) |
| `ttwright-contract` | `contracts` (what a build supports) | `ttwright contracts --json` | `tally ingest` (`import::contracts`) through `cargo xtask catalogue prepare` | **keep**: a file the catalogue reads; `xtask` calls the library instead of the program |
| | `events`, `result` | `ttwright` | `raul-drivers` in process, tests | **drop** as separate schemas (2) |
| `raul-drivers/contracts` (8 files) | `raul-journal`, `raul-config` | the setup pipeline, `raul config` | the same, on a later run | **keep**: on disk (2) |
| | `raul-events`, `raul-addons`, `raul-lod-mods`, `raul-lod-result`, `raul-lod-settings`, `raul-ttw-result` | `raul-legacy --json` | the window's `CliService` and DTOs | **drop**: in-process types once the window calls jobs (6) |
| `nvmod` loose schemas (8 files in `nvmod-core`, `-api`, `-plugins`, `-downloads`, `-install`) | `instance.v2`, `profile.v1` | `nvmod-core` | later runs, MO2 import | **keep**: on disk (2) |
| | `fomod-answers.v1` | the install, saved as `mods/<name>/.nvmod/fomod-answers.json` and read back by `--answers` | `nvmod-install`, `raul-modlist` | **keep**: on disk (1) |
| | `profile-list`, `plugins-list`, `downloads-list`, `downloads-show`, `fomod-events` | `nvmod --json` | the window's DTOs and `fomod_session` | **drop** as separate schemas (5) |
| `nvmod-tools` vendored copies | `contracts/<tool>/` snapshots of `loot-rs`, `lodwright`, `ttwright` output | `tools.lock.toml` pins | `nvmod tools contracts`, `nvmod-tools` | **drop**: the tools stop being programs; the masterlist pin stays |
| `loot-rs contracts` | the sort and check JSON versions (`loot-api` `contracts.rs`) | `loot-cli` | scripts | **drop** as a separate contract; the sort outcome has a generated schema |

Count: 33 schema files; **14 kept** (3 + 3 + 2 + 1 + 2 + 3) and **19 dropped** as separate versioned documents. A "dropped" schema
does not mean the JSON goes away: `--json` stays on every command and prints the job's outcome. What goes is the second source of
truth. The proposal (decision 3) is that the schema of every outcome is generated from its type (`raul schema <job>`), and only the
kept files above keep the integer `schema_version` and the N and N-1 reading rule of plan 8.2 rule 9. The tests that pin a
document today (`lodwright-cli/tests/golden/*.json`, `loot-cli/tests/golden*`, `nvmod-cli/tests/baseline/`) become golden tests of
the outcome.

## 9. Program tests

| Program | Tests in files that start the program (files) | Other tests of the crate | What the move needs |
| --- | --- | --- | --- |
| `nvmod` | 392 (35 files of 36; 232 `covers(..)` calls) | unit 10 | the harness runs `CARGO_BIN_EXE_nvmod`; transcripts in `tests/baseline/` and `tests/golden/` hold the program name and usage text; `sigterm.rs` (4) needs a real process; `masterlist.rs` runs a fake HTTP server; `runlog.rs` (2) reads the run log; `loot_sort.rs` (2) needs `loot-cli` |
| `raul-legacy` | 207 (19 files of 24) | unit 173 (`scene` 11 are off) | the harness runs `raul-legacy`; sandbox environment from `raul-testkit`; `lod_generate.rs` (35, 1,516 lines) starts a real LOD run; `update_flow` needs a fake release server |
| `loot-rs` | 54 (5 files) | unit 33; 4 in-process | golden outputs by hand-written JSON; `no_print`; limits |
| `lodwright` | 45 (5 files) | unit 23; 41 call `run` in process | `kill_resume` and `memory_budget` need a process; golden JSON and text |
| `ttwright` | 25 (1 file) | unit 2 | writes its log next to its executable |
| `lab` | 5 | unit 9 | |
| `raul` | 7 | unit 4 | |
| `tally` | 0 (its 188 integration tests call `tally::cli::run`) | unit 78 | none |
| `nvdev-mcp` | 0 | unit 4 | the tools-equal-requests test becomes a registry test |
| `nvdev-systest` | 1 starts a program (`synth_in_repo.rs`, which runs `git` and `cargo`) | 57 tests; 7 call `nvmod_cli::run`, 1 `raul_cli_legacy::run`, 2 `raul_cli::run` | rewrite those 10 against `raul`; the others call libraries and stay |
| **Total** | **735 program tests** | about 300 more at the command-line level (unit and in-process) | |

Also moving: the window's tests that read the legacy command line (`raul-ui-service/tests/`: `e2e` 15, `parity` 13, `direct_*` 59,
`wiring` 8, and others: 134 in all). The feature catalogues keep their ids because tests carry `covers(..)`; a moved test keeps its
ids and `tally check` proves nothing was lost. Of the 735, nearly all can become in-process tests of the command line's `run`
function (cheap, no sandboxed process), leaving real program tests for what only a process shows: help and usage exit codes,
standard output and standard error split, signals, the environment sandbox, and `--version`. Decision 9.

## 10. Dependency rules and roles that the change touches

- **Family rules** (`xtask/src/deps.rs`). `raul` and `raul-*` (family Raul) may use Base, Data, Play, Sim, Tools, Mod and Diag, not
  Dev. `nvdev-*` (Dev) may use Raul. The one exception today is `("nvengine-testctl", "nvdev-testctl-proto")`. ADR 0056 point 4 needs a
  second: `raul` to `nvdev-lab`, only through an optional dependency behind the feature `lab`. `cargo` does not see a cycle because
  `nvdev-lab` depends on no `raul-*` crate; the lab crates would depend on `raul-job` (the new, small crate below), and `raul-job`
  is a Raul crate that Dev may use.
- **Role rules** (`xtask/src/roles.rs`). `raul` is role `app`; an app may depend on every role except `testkit` and `support`, and
  `nvdev-lab` is role `support`. So the exception has to be written in `roles.rs` too (an optional dependency behind `lab`, named),
  or `nvdev-lab` changes role. A check is needed that the feature `lab` is not in `default`, that no workflow builds with
  `--all-features` (none does today) and that a release profile never turns it on.
- **`xtask` is family `Repository`**: it may use nothing and nothing may use it. Taking in `tally` (family Tools, only `serde`,
  `serde_json` and `toml`) and the lab's command line (`nvdev-lab`, family Dev) means a new row: Repository may use Tools and Dev, and
  the two crates it links for the lab face (`raul-job`, and `raul-cli` for the clap builder). Cost to weigh: `cargo xtask` is the
  entry point to a broken tree, and the more it links, the more a compile error elsewhere takes the entry point down with it. Decision 6.
- **Roles of the new crates.** The `-api` crates are `service`, so they cannot use `clap`, `rmcp` or `tokio` (`OUTSIDE` in
  `roles.rs`); a derive of the command line on their request types is not allowed, but `schemars` and `serde` are. The registry crate
  that holds the specs can be `domain` (data and traits only); the entries that wrap each family's job are `service`; the command-line
  face (`clap`) and the tool server face (`rmcp`, `tokio`) are `driver`; only `raul` (and the desktop shell) is `app` and may join them
  with adapters (`ttwright-media`, store clients, the engine runner). A job that needs an adapter (`ttwright-api` `install` takes an
  `AssetMedia`) therefore receives it from the app through the call's context; the entry cannot link the adapter.
- **`tally` changes role**: it is `app` today because it has a program; with no program it is `support` (used by `xtask` only) or
  `service`.
- **Other files that name the programs:** `.agents/mcp.toml` and its projections `.mcp.json`, `.codex/config.toml`,
  `.gemini/settings.json` (ADR 0055: projections are committed; `cargo xtask agents sync` writes them), `docs/features/lab.md`,
  `docs/components/nvdev.md`, the "Program runs" section of [testing.md](../testing.md) (it builds seven programs by name),
  the ledger entries of the `-cli` crates under `ports/ledger/`, `catalogue/*/` evidence paths, `pr.yml` and `pages.yml` (they run `tally`),
  `tools.lock.toml` (a `loot-rs` entry), and the feature pages (every `Tests:` line names a crate).
- **Areas.** `raul-job`, `raul-jobs`, `raul-mcp` fall in the `raul` area (`crates/raul-*/`). A step that deletes a family's `-cli` crate
  touches that family's area, `raul`, `docs/` and `catalogue/`: `cargo xtask areas --one` refuses it unless the pull request is labelled
  `cross-cutting`. Decision 7.

## 11. Proposal: the job registry

### 11.1 What a job description holds

One description per command path, written once, next to the job's request and outcome types.

| Field | Holds | Today it lives in |
| --- | --- | --- |
| `id`, `path`, tool name | `mods.list`, `["mods", "list"]`, tool `mods_list` | the `Action` enum, `OWN_COMMANDS`, `RequestKind::name`, each `HELP` text |
| `summary`, `help`, examples | one line, then the long text | hand-written `HELP` constants (one page per program) |
| `params` | per parameter: name, type (text, number, switch, path, choice, list, Instance handle, Profile handle), required, default, help, secret, CLI spelling (positional place, long and short flag, repeatable, value name) | hand parsers, `cli_parts.rs`, the request structs |
| `outcome` | the output type and its schema, the text renderer, whether a successful run can mean "found a problem" (`--fail-on`) | `print_report` functions of each `-cli` crate, DTOs of the window |
| `exit` | a map from the outcome and the failure kind to a code; the default is nvmod's set | six sets (section 2) |
| `effect` | `Read`, `Write` (takes the Instance lock, refuses while the game runs), `Spawn` (starts a program), `Network`; whether it has `--dry-run` | `lock.rs`, `run_direct`, `JobEvent::Started.writes` |
| `progress` | none, steps, counts, or an event stream; the label keys | four progress types |
| `cancel` | no, at safe points (nothing is left half done), or keeps a checkpoint (LOD, TTW) | four `CancelToken`s, `JobEvent::Started.cancellable` |
| `faces` | command line, window, tool server: each yes or no, and a reason in words when no | not recorded; the `Action` coverage table for the window |
| `toolset` | `Player` (always built) or `Lab` (only with the feature `lab`) | `nvdev-mcp` is the only server |
| `page` | the feature page that documents it | the page's text |

A job that asks questions (a FOMOD installer) is not interactive in the registry: it ends with an outcome that holds the questions
and takes the answers as a parameter, which is what `nvmod install --json` and `--answers` do today; the command line adds
`--interactive` on top as a loop over that.

### 11.2 What is derived, and by which face

- **Command line** (`raul-cli`, role `driver`). A `clap::Command` tree built from the paths and parameters at start. `clap`'s builder API
  is the documented way to make commands known only at run time. Positional or flag, and the long name, come from the parameter's
  hints; the default long name is the field name in kebab case, which already gives `--dry-run`, `--instance`, `--allow-in-repo`.
  `--help` after any command works because clap does it. `--json` prints the outcome as JSON, the default prints the renderer's text;
  `--events <file|->` writes the progress as lines (the common form of `lodwright --events` and `ttwright --events`). Errors go to
  standard error as one line; the exit code is the job's map. Parsing and printing are pure functions over the descriptions and are
  unit tested once, as ADR 0056 says.
- **Tool server** (`raul-mcp`, role `driver`). `ServerHandler::list_tools` is the registry filtered by tool set and by the `mcp` face; a
  tool's input schema is the request's JSON Schema, its output schema is the outcome's, its annotations come from `effect`; `call_tool`
  deserialises the arguments into the request and runs the same function. Progress goes out as progress notifications and the client's
  cancel reaches the job's cancel token.
- **Window** (`raul-ui-service`, then the desktop shell). One runner: `start(id, params) -> JobId`, `cancel(id)`, and a stream of the
  `JobEvent`s the job table already reads, plus `describe()` that returns the descriptions. The front end gets TypeScript types
  from the schemas, which settles the open question of ADR 0052 ("generated bindings from the service types, or schemas from the
  `-contract` crates") in favour of schemas. `Service`, `Action`, `cli_parts.rs`, `exec.rs`, `inproc.rs` and the DTOs go.
- **Documents.** `raul schema [<id>]` prints a request or outcome schema (replacing seven `contracts`, `schema` and `defaults`
  commands); a command reference is generated; `cargo xtask features` can check that every path appears in a feature page.
- **Tests that read the registry** (replacing the four hand-kept parity checks: `Action` coverage, `RequestKind::ALL` against the
  tools, `raul-legacy` `OWN_COMMANDS`, the baseline transcripts): every id and path is unique; every schema property of a request has
  a parameter and the other way round; every job has all three faces or a reason; names are valid tool names; every exit map is
  complete; no job writes to standard output; every path is named in a feature page; the generated help of a moved command lists the
  options of the old help.

### 11.3 What the runner does once, around every job

Today each program does these itself, or does not: the Instance lock when the job writes (`nvmod-cli/src/lock.rs` and
`raul_core::instance_lock`, and again in the window's `run_direct`); the run log of ADR-0012 (`logging.rs`, 167 lines); SIGINT and SIGTERM
turned into a cancel and exit 4 after the step is rolled back (`sigterm.rs`); a panic turned into an internal error; redaction of the
home folder; the Nexus key handed over on standard input (`take_key_handoff`); settling a half-done self-update at start; the
sandboxed environment (`Context`). The seams that adapters fill (the media of `ttwright-media`, the store clients, the process runner,
the clock) are fields of an environment that `raul` builds and the registry passes to the job; no entry names an adapter.

### 11.4 Three designs

| | A. Trait objects, typed adapters | B. A declarative table and generated code (`build.rs`) | C. A derive macro on the request |
| --- | --- | --- | --- |
| Where a job is written | a spec (data) and a closure over the `-api` function, one `register` call, in `raul-jobs` | a TOML table of descriptions; a `build.rs` writes the registry and the typed calls | `#[derive(Job)]` with attributes on the request struct, in the `-api` crate; collected by hand or by a link-time registry |
| New code, rough | `raul-job` 900 lines; about 20 lines per job (160 jobs: 3,200); faces 2,500 | generator 1,500; about 10 lines of TOML per job plus code for odd ones; faces 2,500 | macro crate 2,000; 5 lines per job; faces 2,500 |
| New dependencies | none | none (`toml` and `serde` are in the lock) | `inventory` or `linkme` for collection (neither is in `Cargo.lock`), or a hand list; our own proc-macro crate |
| Parameter against request | a test (schema properties against parameters) | generated code fails to compile on a mismatch | the derive reads the fields |
| Build effects | none beyond more code | `build.rs` re-runs on a table change; thousands of generated lines | a proc-macro compile in every `-api` crate |
| Reading a failure | plain Rust | error points into generated code | error points into a macro expansion |
| Fit with roles | spec crate `domain`, entries `service`, faces `driver` | a build script in a `service` crate | `roles.rs` lets a `support` crate be used only by a build script, so a derive crate needs a role rule of its own |
| Reversible | yes; entries are data, a derive can write them later | no: the table is a second language | no |

### 11.5 Recommendation: A

A trait-object registry with typed adapters, specs as data and no new dependency.

- `raul-job` (role `domain`): `JobSpec`, `ParamSpec`, the unified `Event`, `Failure` and `ExitMap`, the `Job` trait with
  `fn spec(&self) -> &JobSpec` and `fn run(&self, params: serde_json::Value, ctx: &mut Ctx) -> Result<Done, Failure>`.
- `raul-jobs` (role `service`; the name plan 8.3 reserves): one `register::<Request, Output>(spec, |request, ctx| family_api::job(&request,
  &mut ctx.progress(), ctx.cancel()))` per job; Raul's own jobs (`setup`, `update`, `engine`, `modlist`, `config`) are written here as
  functions of the standard shape over `raul-core`, `raul-drivers` and `raul-modlist`.
- `raul-cli` and `raul-mcp` (role `driver`), the window's runner in `raul-ui-service`, and `raul` (role `app`) which builds the registry,
  fills the environment with adapters and, with the feature `lab`, adds the lab's entries.
- Parameters come from the request's JSON Schema (`schemars` 1 is in the workspace; its doc comments become the help, and the request
  types of `nvmod-api` already carry doc comments on every field); the CLI-only hints are a few words per entry.

Why: it is the smallest change that gives one description with three faces; it uses what the workspace has (`clap` 4 with its builder
API, `rmcp` 3.12 with a handler that lists tools from data, `schemars` 1, `serde_json`); the lab's server already follows the same idea at
small scale (a request type, a server with one tool per request, a test that the two lists agree); and nothing in it cannot be undone.
B adds a second description language and moves type errors into generated code; C needs a collector dependency and a new kind of crate in
every `-api` crate for a check (parameters against fields) that a registry test gives as well.

What is common in Rust projects, as far as this workspace's own libraries show: a command line is written with `clap`'s derive on a
struct per command; an `rmcp` server is written with `#[tool]` methods taking `Parameters<T>` where `T` is `Deserialize` and `JsonSchema`;
the two usually share a library of typed requests and drift in names and help, which is the drift this repository found in its feature
pages. Making the command line from data at run time is what clap's builder API is for. This was not checked against other projects.

### 11.6 What the `-api` crates need before their jobs are entered

- `JsonSchema` on the requests and outcomes (43 request structs in `nvmod-api` already derive `Serialize` and `Deserialize`; only
  `profile_ops.rs` derives `JsonSchema`); `schemars` is allowed in a `service`.
- An adapter per family from its progress, cancel and error types to the unified ones (section 5). Converging the four `CancelToken` and
  progress types into `nvbase-jobs` (where plan 8.3 put the shape) shrinks the adapters; it can follow step 3 (decision 12).
- New `-api` jobs for the 36 `nvmod` commands that bypass it, and the 77 `raul-legacy` commands: for each, a function of the standard
  shape (request, progress, cancel, outcome) next to the code it wraps. The read-only ones are one-line wrappers; the writing ones
  (`mods rename`, `create`, `clone`, `hide`, `unhide`, `note`, `category`, `overwrite`, `sweep`, `profile apply`, `finish`) also need the
  lock and the journal, which `nvmod-install` and `nvmod-profile` do today inside the command line.

### 11.7 Measure before step 1

The binary `raul` now links `clap` and `nvplay-install`. With the registry it links `rmcp`, `tokio` (the tool server needs it; the rest
is synchronous), and each family's `-api` crate as steps land. The cold build of `raul`, its link time and its size should be written down
at step 0 and again at step 1, because the family programs are small today and the cost of one program that links everything has not
been measured. The same note's build-cost measurements for the test builds ([test-build-cost-2026-12-14.md](test-build-cost-2026-12-14.md))
give the method.

## 12. The command tree of the single `raul`

ADR 0056 names thirteen words (`mods`, `profile`, `sort`, `picks`, `lod`, `ttw`, `saves`, `backup`, `doctor`, `play`, `game`, `engine`,
`inspect`). The existing commands need sixteen more places; nothing here is final until the owner answers decision 4. About 160
command paths in all (the 189 of section 3 less merged and dropped forms, plus the new `schema` and `mcp`).

| Word | Holds (leaf commands) | From |
| --- | --- | --- |
| `setup` | the one-run pipeline, `--resume`, `--restart` | `raul-legacy setup` |
| `instance` | `init`, `import-mo2`, `undo`, `trash [clean\|empty]` | `nvmod init`, `import-mo2`, `rollback`, `trash` |
| `profile` | `create list copy rename delete select set apply finish stage`, `versions list\|save\|update\|discard\|revert\|delete`, `stable record\|show\|revert` | `nvmod profile`, `stage`; `raul-legacy versions`, `stable` |
| `mods` | `list install reinstall reconfigure enable disable reorder remove rename create clone hide unhide note unlisted adopt conflicts tree`, `separator add\|rename\|remove\|move`, `category set`, `downloads list\|show\|install\|hide\|unhide\|forget`, `overwrite list\|create-mod\|move\|delete\|sync\|sweep` | `nvmod mods`, `install`, `conflicts`, `tree`, `downloads`, `overwrite`, `sweep` |
| `plugins` | `list enable disable move lock unlock` | `nvmod plugins` |
| `sort` | `sort`, `check`, `files`, `rules update\|status` | `nvmod sort`, `loot-rs sort\|check`, `raul-legacy loot rules` |
| `picks` | new area; no command exists | ADR 0056 |
| `lod` | `request plan estimate masters mods generate verify probe landmarks bands heightmap`, `settings show\|set\|unset\|reset\|undo` | `raul-legacy lod`; `lodwright` |
| `ttw` | `install inspect extract verify logs` | `raul-legacy ttw`; `ttwright` |
| `saves`, `backup` | `list backup check checksum restore transfer`; `create list prune restore` | `nvmod saves`, `backup` |
| `doctor`, `verify` | `doctor [--base <dir> \| --instance <dir>]`, `verify` | `nvmod doctor`, `verify`; `raul doctor` (stub) |
| `play`, `run`, `exec` | `play [--stop]`; `run <title\|path>`; the executables registry `list add edit remove import` | `raul-legacy run`; `nvmod run`, `exec`; `raul play` (stub) |
| `game` | `find` (a folder, or the store libraries), `space`; later `get`, `verify` | `raul game find`; `raul-legacy detect`, `space`; `ttwright detect` |
| `engine` | `status channel update rollback remove use`; later `list`, `install` | `raul-legacy engine`, `target`; `nvmod target` |
| `inspect` | `pe catalog nvse-usage`; later the data inspector | `nvmod pe`, `catalog`, `nvse-usage` |
| `modlist` | `list show plan masters export fetch watch fill nexus choices install enable` | `raul-legacy modlist` |
| `settings` | `display show\|set`, `game show\|set` | `raul-legacy display`, `game` |
| `config`, `update`, `tools`, `addons` | `list get set unset`; `check status download install rollback self-check auto`; `list verify fetch trust run`; `list apply` | the same words of `raul-legacy` and `nvmod` |
| `account` | `nexus-key set\|clear\|status`; later `login`, `status` | `raul-legacy nexus key` |
| `report` | `bundle`, `bug` | `raul-legacy support-bundle`, `report bug` |
| `version`, `schema`, `mcp`, `help` | one version document; request and outcome schemas; the tool server (`--tools player` by default, `lab` only in a build with the feature); help | `--version` of every program; the seven schema commands; `nvdev-mcp` |

**Renames that change a word the user typed**

| Old | New | Why |
| --- | --- | --- |
| `raul-legacy game show\|set` | `raul settings game show\|set` | `raul game` is the game's files (plan 8.5) |
| `raul-legacy lod plan` (prints the request) | `raul lod request` | `lodwright plan` already means the terrain plan, which becomes `raul lod plan` |
| `nvmod target <vanilla\|nv-rs>` | `raul engine use` | plan 8.5 puts engine choice under `engine` |
| `nvmod rollback`, `trash` | `raul instance undo`, `trash` | one place for "go back" next to `profile versions` |
| `nvmod pe\|catalog\|nvse-usage` | `raul inspect …` | ADR 0056 point 3 |
| `raul-legacy detect`, `ttwright detect` | `raul game find` | one finder (group 2 of section 4) |
| `raul-legacy support-bundle` | `raul report bundle` | next to `report bug` |
| `raul-legacy nexus key` | `raul account nexus-key` | accounts in one place |
| `raul-legacy loot rules` | `raul sort rules` | next to the thing it feeds |
| `raul-legacy run --stop` | `raul play --stop` | stopping what `play` started |
| `loot-rs sort`, `check` (files) | `raul sort files`, `raul sort check` | the file forms of the sort job |
| `lodwright generate --data … --out …` | `raul lod generate --data … --out …` (no Instance) or `--instance` | one job, two ways to name its input |
| `nvmod tools contracts`, `lodwright contracts\|schema\|defaults`, `ttwright contracts\|schema`, `loot-rs contracts` | `raul schema <id>` | seven commands become one |

**Commands to drop, with the reason**

| Command | Reason |
| --- | --- |
| `raul-legacy install-nv-rs`, `nvmod-help` | the first prints "this command is gone"; the second shows nvmod's page, which no longer exists as a second page |
| `raul-legacy` `help <command>` redirect to one page, `program_name.rs` | each command has its own help; one program name |
| `lodwright doctor <folder>` | only says that the folder exists; `raul doctor` and `lod plan` say more |
| `nvmod tools contracts`, and the pinned entries and vendored snapshots for `loot-rs`, `lodwright`, `ttwright` in `tools.lock.toml` | the tools are not programs any more |
| `raul-legacy bench`, `bench compare` | they need testkits, which shipped code never links; become `cargo xtask bench` |
| `raul-legacy scene`, `stability`, `bench game` | already compiled out; they belong to the lab (plan 14.2, `bench_run`, `smoke_run`) and need the engine |
| `ttwright logs` writing next to the executable | the log goes to the state folder like every other run log |
| every program's own `--version` | `raul version` |
| `lab …`, `tally …`, `nvdev-mcp` as programs | `cargo xtask lab …`, `cargo xtask tally …`, `raul mcp --tools lab` |

## 13. The order of areas

Every step is one pull request that can merge alone: after it, the moved area exists once, in `raul`, with its tests moved, and the old
program has lost exactly those commands (or is deleted when it has none left). Sizes are lines of Rust moved or deleted plus lines added,
from the counts above; they are estimates, and "tests" are the program tests of section 9 that move or change.

| Step | Area | Jobs added | Commands | Tests that move | Deleted | Pages to update | Size | Needs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | **The registry, and the game area** | the registry itself; `game.find` (and `version`) | `raul game find`, `raul version` | the 7 `raul` program tests, 1 systest, 3 unit tests of `raul-cli`'s enum | the hand enum of `raul-cli` (143 lines) | `game-discovery`, `raul-commands` | +4,000 (`raul-job` 900, `raul-jobs` 300, `raul-cli` rewrite 1,200, `raul-mcp` 700, runner 600, tests 300), -143 | nothing new; `nvplay-install` |
| 1 | doctor and verify | `doctor`, `verify` (first `nvmod-api` jobs, first exit map 0/1/3, first progress) | `raul doctor`, `raul verify` | `base` 19, `base_masters` 6, `verify` 10, part of `cli` (about 40); window `direct_reads` uses | `doctor.rs` 123, `verify.rs` 102 of `nvmod-cli` | `doctor`, `verify-install` | +900, -225 | step 0; unit adapters for `nvmod-api` |
| L | lab and the tool server | `lab.status`, `lab.runs.list`, `lab.fixture.generate`, `lab.engine.check` | `raul mcp --tools lab`, `cargo xtask lab …` | 5 program, 9 unit (`nvdev-lab-cli`), 4 (`nvdev-mcp`) | `nvdev-lab-cli` 443, `nvdev-mcp` 243 | `lab`, `nvdev`, `PLAN` 14, `bootstrap-status`; projections of `.agents/mcp.toml` | +500, -700 | step 0; `deps.rs` and `roles.rs` exception for feature `lab`; the decision on `xtask` |
| T | tally into `xtask` | none (tally stays a library) | `cargo xtask tally …` | none (its 188 tests are in process) | `tally/src/main.rs` (11); its role changes | `feature-catalogues`, `contributor-checks`; `pr.yml`, `pages.yml`, `catalogue.rs` | +300, -11 | decision 6 |
| 2 | instances, profiles, staging, targets | `instance.init`, `instance.import_mo2`, `profile.*`, `stage`, `engine.use`, `versions.*`, `stable.*` | `raul instance`, `profile` | about 92 | about 1,270 lines of `nvmod-cli` and `raul-legacy` | `profiles`, `staging`, `mo2-import`, `engines-and-versions`, `backups` | +2,000, -1,270 | steps 0, 1 |
| 3a | mods, plugins, conflicts, tree | `mods.*` (13 new `-api` jobs for the verbs that bypass it), `plugins.*`, `conflicts`, `tree` | `raul mods`, `plugins` | about 86 | about 1,150 lines | `mod-list-and-priority`, `plugin-order`, `mod-conflicts-view` | +2,200, -1,150 | step 2 |
| 3b | packages: install, downloads, trash, undo, overwrite, sweep | `install.*`, `downloads.*`, `trash.*`, `overwrite.*`, `rollback` | `raul mods install`, `downloads`, `instance undo\|trash`, `mods overwrite` | about 92 | about 2,030 lines | `mod-install`, `installer-packages`, `downloads`, `undo-and-trash`, `overwrite-folder` | +2,600, -2,030 | step 3a; the FOMOD answer protocol |
| 3c | backup and saves | `backup.*`, `saves.*` | `raul backup`, `saves` | about 15 | about 610 lines | `backups`, `saves` | +700, -610 | step 2 |
| 4 | sort | `sort`, `sort.check`, `sort.files`, `rules.*` | `raul sort` | `nvmod` `sort` 23, `sort_requirements` 5, `masterlist` 5, `loot_sort` 2; `loot-rs` 54; legacy `stable` and sort tests (about 101 in all) | **`loot-cli` (1,445 + 5,286 tests)**; the `loot-rs` pin and snapshots in `tools.lock.toml`; ledger entry | `load-order-sorting`, `pinned-tools` | +1,800, -3,200 | step 0; a `loot-api` adapter; decision 8 |
| 5 | LOD | `lod.*` (11), including `generate` over `lodwright-api` | `raul lod` | legacy 58, `lodwright` 86 | **`lodwright-cli` (2,431 + 5,122 tests)**; `raul-legacy` `lod`, `lod_settings` (1,014) | `lod-generation`, `lod-inspection` | +3,500, -3,450 | step 0; the `.lod-*.json` request file decision |
| 6 | TTW | `ttw.*` (6) | `raul ttw` | 17 + 25 + 2 | **`ttwright-cli` (875 + 615 tests)**; `raul-legacy` `ttw` (297); `xtask catalogue` stops spawning `ttwright` | `ttw-install` | +1,200, -1,170 | step 0; `AssetMedia` handed in by `raul` |
| 7 | play, run, exec, engine, addons, tools, inspect | about 30 | `raul play\|run\|exec\|engine\|addons\|tools\|inspect` | about 130 (`run` 13+3, `exec`, `engine`, `tools` 14, `nvse_usage` 7, `sigterm` 4) | about 4,000 lines of `nvmod-cli` and `raul-legacy` | `launch-and-run`, `profile-launch`, `pinned-tools`, `nvdata-inspector` | +4,500, -4,000 | steps 2, 3a; the `nvplay-api` decision |
| 8 | setup, modlist, config, update, account, settings, report | about 40 | the rest of the table in section 12 | about 200 | about 7,900 lines of `raul-legacy` | `setup-pipeline`, `mod-lists-and-collections`, `self-update`, `bug-report`, `game-settings` | +8,000, -7,900 | everything above |
| End | delete `raul-cli-legacy`, `nvmod-cli`, the window's command-line path | none | none | the harness | `raul-cli-legacy` (17,178 + 8,614), `nvmod-cli` (7,030 + 21,224), `raul-ui-service` `CliService`, `exec.rs`, `inproc.rs`, `cli_parts.rs`, `dto.rs` (about 2,200 lines), `raul-drivers` `raul-events` | `where-things-go`, `port-map`, `testing`, `components/raul`, five ledger entries | -2,500 net | step 8 |

The steps are tracked as issues: [#2](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/2) for step L and [#3](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/3) to [#12](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/12) for the other steps (2 to 8 and the end). Step T is done. The issue says what a step holds and how far it is; this table stays as the estimate of 2026-12-14.

**Step 1 status.** `raul doctor` and `raul verify` exist as jobs over `nvmod-api`. The old commands still work and are duplicates
to delete when the area moves: `raul-legacy doctor` and `raul-legacy verify` (pass-throughs), `nvmod doctor` and `nvmod verify`
(`doctor.rs` 123 and `verify.rs` 102 lines of `nvmod-cli`, with their tests), and `raul-legacy detect` once `raul game find`
reports the storefront and the missing DLC masters.

**Why step 0 is the registry plus `game find`.** It is the one area that already works in `raul` (so the first version of every face is
tested against a command that has a known good answer), it has the fewest dependencies of any area (one adapter crate, `nvplay-install`,
nothing of the nvmod family, no Instance, no lock, no writes), it is read-only (nothing to roll back if the registry is wrong), and it
deletes a hand-written enum so the registry is shown to replace code. A larger first area (doctor) would have to settle progress, exit
maps and the Instance lock in the same pull request that creates the registry; it goes second for that reason, and it is the first
area that needs `nvmod-api` (nothing of the nvmod family needs the engine). `raul-legacy detect` and `space` were considered and not
chosen: they sit on `raul-core`, which is seeded and not yet split.

**Order of the rest.** Steps L and T have no dependence on 1 to 8 and can go in any order after 0 (L needs the feature rules; T needs
decision 6). Steps 2, 3 and 4 depend on 1 only for the exit map. LOD and TTW (5, 6) can go before 3 if the owner wants the two
generated-content programs gone first; they have the smallest connection to the Instance (they need a Profile name, not the Mod
folders). Each step ends with `cargo xtask check --changed` and the catalogue's `tally check` (a moved test keeps its `covers(..)` ids).

**While a step is open** the pull request needs the label `cross-cutting` (it touches the family area, `raul`, `docs` and, for
steps with a deleted crate, `ports/` and `catalogue/`), unless the step is split into three (add the jobs and the `raul` command; move
the tests; delete the old command and update pages). Splitting leaves the area in two programs between merges, which is the state the
ADR is meant to end. Decision 7.

Total over all steps: about 29,600 lines of command-line source deleted (`raul-cli-legacy` 17,178, `nvmod-cli` 7,030, `lodwright-cli`
2,431, `loot-cli` 1,445, `ttwright-cli` 875, `nvdev-lab-cli` 443, `nvdev-mcp` 243) and about 41,000 lines of their tests moved or rewritten; about
33,000 lines added, of which about 5,000 are the registry and its three faces and the rest are jobs. The net is small because most of the code
under the commands (`nvmod-*`, `lodwright-*`, `raul-core`) does not move.

## 14. Risks

| Risk | What goes wrong | What lowers it |
| --- | --- | --- |
| The registry is wrong and 160 jobs are written against it | each job needs rework | step 0 is read-only and has one job; step 1 has the first real shape; no more than three jobs per area are entered before the area's tests pass |
| One program that links everything | build time, link time and size; a broken crate stops all of `raul` | measure at steps 0 and 1 (section 11.7); `cargo xtask check <component>` keeps testing a crate alone |
| `raul` links `tokio` and `rmcp` for a server few use | binary size, start time | the server is a driver crate behind the `mcp` command; measure whether the cost is in `raul` start |
| Tests of the old programs are the only proof of exit codes and text | a moved command prints something a script reads differently | golden tests move with the command, and a diff of the old and new `--json` output is the step's check; where output changes on purpose the page and the step say so |
| The FOMOD protocol and other prompts | a tool server cannot prompt | the "needs answers" outcome of section 11.1 |
| Seeded crates (`raul-core`, `raul-drivers`, `raul-ui-service`) are over the size limit and have `Seeded-Long-File` markers | new code beside them cannot grow them | the step that moves a module splits it; the lint warns at 800 lines |
| The window and the command line stay on two paths for a long time | two bugs per fix | the window moves to the registry's runner at step 1 for the area just moved, one area at a time (`DirectJob` for that area is deleted in the same step) |
| `cargo xtask` links more crates | the entry point breaks with the tree | decision 6 |
| The lab's tools reach a player build | a player's `raul mcp` shows lab tools or the `lab` feature is in a release | feature `lab` is not default; a check in `xtask deps` fails if a manifest or workflow enables it outside the lab and CI; the tool list test builds both ways |
| A path named in text of docs or tests changes without a link check | stale pages | `cargo xtask features` and the page-names-every-path test of section 11.2 |
| People's scripts use `nvmod`, `lodwright`, `loot-rs` or `ttwright` | they stop working | the move is breaking by decision; each step's page says the old and the new command; old programs are kept until their last command has moved (nothing is aliased) |
| Four `CancelToken` and progress types are adapted, not unified | extra code at each entry | decision 12 |

## 15. Open decisions for the owner

Each has options and a recommendation. Numbers are used above.

1. **Exit codes.** (a) One set for every command: nvmod's (0 ok, 1 found a problem, 2 refused, 3 verification failed, 4 failed or cancelled, 5 usage); (b) keep the family sets per command; (c) a new set. *Recommend (a), with 4 for "cancelled" and "failed and rolled back" as today.* It changes `raul`'s usage code from 2 to 5 and `loot-rs`' 2 from "bad input" to 5; a page lists the table.
2. **Long jobs in the tool server.** (a) Run inside the server's process with progress notifications and cancel; (b) detached supervisor with a `job_id`, as plan 14.3 for the lab; (c) refuse jobs longer than a few seconds in the tool set. *Recommend (a) for the player set (one server per client, the job ends when the client does and the journal resumes it) and keep (b) for the lab.*
3. **What happens to the versioned `--json` schemas.** (a) Generate every schema from its outcome type and pin only the 14 files other programs, CI or later runs read (section 8); (b) keep all 33 as contracts; (c) drop all and version nothing. *Recommend (a).*
4. **The command tree** (section 12): the thirteen words of the ADR plus `setup`, `instance`, `modlist`, `settings`, `config`, `update`, `tools`, `addons`, `account`, `report`, `schema`, `version`, `mcp`, `run`, `exec`, `verify`. Options: (a) as drawn; (b) fewer top words with more under `mods` and `profile`; (c) flat names for the common ones. *Recommend (a); the renames table lists the words a person must relearn.*
5. **Paths and confirmations in the player tool set.** (a) Instance and Profile names, file names from the downloads folder, never a free path, and elicitation before a job that deletes; (b) paths allowed under a configured root; (c) no destructive tools. *Recommend (a) and (c) for the first release: no `remove`, `delete` or `trash empty` tool until elicitation is proven.*
6. **`xtask` and the Repository family.** Taking in `tally` and the lab needs `xtask` to link them. (a) Allow Repository to use Tools and Dev for these named crates; (b) keep `cargo xtask tally` and `cargo xtask lab` as thin spawns of `cargo run -p …` (so no program is removed, only a name); (c) tally stays a separate program and only the lab moves. *Recommend (a) for `tally` (three light dependencies, same as `xtask`'s own) and `raul mcp --tools lab` for the lab, with `cargo xtask lab` spawning `raul` in a `lab` build.*
7. **One area per step.** (a) The `cross-cutting` label for each migration step; (b) split each step into three, as in section 13; (c) widen what `areas.toml` allows for a step named in the plan. *Recommend (a), with the step's Task naming the area list, and the same check that no unrelated file is edited.*
8. **The no-Instance forms and request files** (`lodwright generate --data … --out …`, `--request FILE`, `loot-rs sort --plugins … --data …`). (a) Keep as options of the one job (`--instance` or the explicit folders); (b) drop: the job takes an Instance only; (c) keep only the request file. *Recommend (a) for the files form of `sort` and `lod generate`: CI and the testkit use them; drop `--request FILE` when step 5 lands unless a script needs it.*
9. **Where program tests live.** (a) Most as in-process tests of `raul-cli`'s `run` (the sandbox, the golden text), a few real program tests in `crates/raul/tests`; (b) all as program tests; (c) all in process. *Recommend (a): the 735 program tests cost seconds each because they start a program; section 9 lists what needs a process.*
10. **The `lab` exception.** (a) One `EXCEPTIONS` row in `deps.rs` and a matching `roles.rs` rule, both naming `raul` and `nvdev-lab` and the feature `lab`, plus a check that `lab` is off by default and in release; (b) move `nvdev-lab` out of Dev. *Recommend (a), as the ADR says.*
11. **Where `bench`, `scene` and `stability` go.** (a) `cargo xtask bench` for the testkit benchmark, the lab for the rest; (b) keep a `raul-bench` program; (c) drop. *Recommend (a): shipped code never links a testkit.*
12. **One progress and cancel type.** (a) Converge the four families on `nvbase-jobs` (one `CancelToken`, one `Progress`, one `Outcome`) after step 3; (b) adapt at each entry for good. *Recommend (a): the plan already put the shape there and nothing uses it.*
13. **`nvplay-api`.** `game find` and `play` need a job crate; (a) a new `nvplay-api` (role `service`) in step 7; (b) put the job in `nvplay-install` (adapter) in step 0 and split later. *Recommend (b) for step 0 only, to keep the first step small, and (a) before `play` moves.*
14. **The window.** (a) Replace `Service`, `CliService`, `Action` and the DTOs with the registry's runner area by area, and generate TypeScript types from the schemas; (b) keep `Service` and generate it from the registry; (c) keep the window on the command line until step 8. *Recommend (a); it settles the question ADR 0052 left open.*

No new dependency is proposed with design A. A collector crate (`inventory` or `linkme`) is the only one design C would add; if the owner prefers C, it
needs its own dependency change (rule 7 of `AGENTS.md`).

## 16. What stays true until an area has moved

- The family programs and `raul-legacy` keep working and keep their tests; nothing is renamed or removed in them before the step that
  moves its area.
- A feature page keeps naming the program that has the command today; each step edits the page of the area it moves, in the same pull request
  (rule 13 of `AGENTS.md`).
- `raul` keeps only `play` and `doctor` (stubs that say "not available yet") and `game find` until steps 0 and 1.
- No area is in two programs after its step; before it, an area is in one program only, apart from the duplicates of section 4.
- Exit codes, `--json` documents and file formats do not change in the step that does not name them. The kept contracts of section 8 and the
  on-disk files keep their versions and the reading rule of plan 8.2.
- The ledger entries of the `-cli` crates stay until the crate is deleted; the step that deletes the crate changes the entry.
- `cargo xtask` stays the repository's entry point throughout; `tally` and `lab` keep working as programs until steps T and L.

## 17. What was not verified

- The program-test counts are an upper bound (a file that starts the program may hold a test that does not); the in-process count of
  `lodwright-cli` (41) is what `run` calls.
- Line sizes of the steps are estimates; the added lines in particular come from the per-module sizes, not from a drafted design.
- The `rmcp` calls named in section 7 were read in the local cache of version 3.12.0 and the lock holds 3.12.1; step 0 starts with a
  spike that lists and calls one tool from data on the locked version.
- Which options of each command are covered by tests was not mapped; the first step of each area lists them from the test files.
- What other Rust projects do was not surveyed (section 1).
- Build time and binary size of an all-in-one `raul` were not measured.
- The nine compiled-out `raul-legacy` commands (`scene`, `stability`, `bench game`) were read from the help only.

## Decisions

The owner answered on 2026-12-14. Step 0 of section 13 is built on these answers. A question that is not listed as decided
keeps its recommendation as a default that no step-0 work depends on, and still waits for the owner.

| Question | Option chosen | What it means for step 0 |
| --- | --- | --- |
| Registry design (section 11.4 and 11.5) | A: a typed registry of job specs. `raul-job` (role `domain`) holds the spec types and the `Job` trait; `raul-jobs` (role `service`) holds the entries. Parameters and the tool input and output schemas come from the request and outcome types through `schemars`; `raul-cli` builds its command tree at run time with clap's builder from the specs. No new external dependency. | The registry and `game find` are built in that shape. |
| 1. Exit codes | (a) One set: nvmod's 0 to 5, mapped from job outcomes in one place. | `raul-job` maps an outcome to 0 ok, 1 a problem found, 2 refused, 3 verification failed, 4 failed or cancelled, 5 usage. `raul`'s usage code changes from 2 to 5. |
| 2. Long jobs in the tool server | (a) They run inside the server's process, with progress and cancel. | `raul mcp` runs a job on a worker thread and sends progress notifications; the client's cancel stops the job. |
| 3. Versioned `--json` schemas | (a) Generated from the outcome types; only a contract that another program or a file reads stays pinned. | `--json` prints the outcome; `raul schema` prints the generated schemas. |
| 5. Paths and confirmations in the player tool set | (a) and (c), for the first release: names, never free paths; read and plan only. No tool deletes, installs, deploys or launches. | A spec marks per parameter which faces may pass it; a job that changes anything is not listed and is refused by `raul mcp`. The path form of `game find` is a command-line-only parameter. |
| 9. Where program tests live | (a) Mostly in-process: parsing, help, printing and exit mapping are pure functions with unit tests; a job is tested where it lives; very few real program runs. | At most three program tests in this step. |
| 10. The `lab` exception | (a) One `EXCEPTIONS` row and a rule in the roles check for `raul` on `nvdev-lab` behind the feature `lab`, and a check that `lab` is off by default and in release builds. | Built in this step. Moving the lab's tools to registry entries is done only if small; otherwise step L covers it. |
| 12. One progress and cancel type | (a) Converge on `nvbase-jobs`. The registry accepts only the uniform shape (request, progress, cancel, outcome) from the start. | `nvbase-jobs` gains what the shape lacked, and is unit tested there. |
| 13. `nvplay-api` | (b) For step 0 the job of `game find` lives in `nvplay-install`; `nvplay-api` comes before `play` moves. | The job is a function of `nvplay-install`. |
| 14. The window | (a) The window moves to the registry's runner and gets TypeScript types generated from the schemas. | In step 0 only the runner API and the schema export exist; no window change. |
| Game install rule (a separate decision) | A folder is a game install only when the game's executable is present next to `Data`. Its version is read as data and reported. | One function in `nvplay-install`, used by `game find`; `raul game find` and `raul-legacy detect` now agree on the executable. |

Not answered, so still open: 4 (the command tree), 6 (`xtask` and the Repository family), 7 (one area per step), 8 (the no-Instance
forms and request files) and 11 (where `bench`, `scene` and `stability` go). Step 0 needs none of them.
