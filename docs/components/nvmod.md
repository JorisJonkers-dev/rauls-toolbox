# nvmod

Mod management: instances, profiles, installs, deployment, conflicts, sorting.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvmod-core`](../../crates/nvmod-core/) | domain | Shared types of nvmod: severities, findings, the plain form of a path and the Instance and Profile data model with its schema. |
| [`nvmod-api`](../../crates/nvmod-api/) | service (4 edge files) | The library API of nvmod: typed requests and results for mods, the Load order, saves and the run plan, with progress, cancel and copyable errors, called in process. |
| [`nvmod-cli`](../../crates/nvmod-cli/) | app | Command line of nvmod. |
| [`nvmod-testkit`](../../crates/nvmod-testkit/) | testkit | Builds synthetic MO2 instances, base game stand-ins and mod archives in code, so no real game or mod file is ever needed. The PE, BSA, plugin and save generators are in `nvdata-testkit`. |
| [`nvmod-assets`](../../crates/nvmod-assets/) | domain | Asset groups and picks: sorts the files of mods into named groups by rules that are data, classifies them, validates the picks of a Profile and resolves the winners by the same rules as `nvdata-vfs` (from `nvdata-precedence`). It reads and writes nothing: `nvmod-instance` reads the picks and the rules of an Instance, `nvmod-conflicts` the files of the mods. Staging, the conflict view and `nvmod picks` / `nvmod groups` use it ([feature page](../features/asset-groups-and-picks.md), [ADR 0054](../adr/0054-asset-groups-and-picks.md)). |
| [`nvmod-backup`](../../crates/nvmod-backup/) | service (6 edge files) | Snapshots of a profile's lists and INIs: create, list, restore and prune, with a manifest of hashes. |
| [`nvmod-catalog`](../../crates/nvmod-catalog/) | domain | The NVSE plugin catalogue (data/nvse-plugins.toml): loading, validation and lookup. |
| [`nvmod-conflicts`](../../crates/nvmod-conflicts/) | service (3 edge files) | File-level conflicts between the Mods of an nvmod profile and the virtual Data tree (read only). Winners, and the order of the copies that lose, come from `nvdata-vfs`, the one source of file precedence (picks are its override ranks); the archive axes put the archives of the report in its INI and plugin tiers. It keeps no winner rule of its own. Module `groups` reads what the mods offer to the asset groups. |
| [`nvmod-doctor`](../../crates/nvmod-doctor/) | service (4 edge files) | The read-only NVSE doctor: composes PE inspection, the catalogue and the MO2 import into one report. The winner of a plugin DLL and the copies it hides come from `nvdata-vfs`. |
| [`nvmod-downloads`](../../crates/nvmod-downloads/) | service (3 edge files) | The downloads library of an nvmod Instance: the archives of a downloads folder with their MO2 .meta files, matched to installed Mods, hashed on request. |
| [`nvmod-mo2`](../../crates/nvmod-mo2/) | service (3 edge files) | Mod Organizer 2: reads an MO2 instance, its modlist, `meta.ini`, categories and Wine paths, and imports a profile into an nvmod Instance; never writes to the MO2 instance. |
| [`nvmod-instance`](../../crates/nvmod-instance/) | service (7 edge files) | The nvmod Instance: storefront detection of a base copy, the Instance skeleton on disk, and the picks of a Profile with the asset rules of the Instance (`picks`). |
| [`nvmod-journal`](../../crates/nvmod-journal/) | service (2 edge files) | The rollback journal of an nvmod Instance: entries, backups, undo and rollback. |
| [`nvmod-sort`](../../crates/nvmod-sort/) | service (1 edge file) | The Load order of a Profile: sorted by loot-rs, written to plugins.txt and loadorder.txt, and encoded in plugin file modification times. |
| [`nvmod-install`](../../crates/nvmod-install/) | service (8 edge files) | Installs a Mod from an archive into an nvmod Instance: extraction, FOMOD inference, profile files, journal and rollback. |
| [`nvmod-plugins`](../../crates/nvmod-plugins/) | service | Reads and edits the plugin list of an nvmod profile: enable, disable, move, lock. It asks the view of `nvmod-conflicts` (and so `nvdata-vfs`) which Mod provides a plugin file. |
| [`nvmod-profile`](../../crates/nvmod-profile/) | service (5 edge files) | Profile materialisation: the per-profile game INIs, the INI tweak merge, local saves, the plugin lists and archive invalidation, placed in a Wine prefix before a... |
| [`nvmod-plan`](../../crates/nvmod-plan/) | service (3 edge files) | Runs the game and tools through an Instance's staged view: the executables registry, the Instance lock and the launch plan. |
| [`nvmod-runner`](../../crates/nvmod-runner/) | service (2 edge files) | The one subprocess runner of nvmod: argument vector, timeout, output cap and a scrubbed environment (ADR-0005). |
| [`nvmod-saves`](../../crates/nvmod-saves/) | service (5 edge files) | Saves are never damaged: list, back up, restore, transfer and check the saves of a profile, and guard them across a run. |
| [`nvmod-deploy`](../../crates/nvmod-deploy/) | service (7 edge files) | Builds the Staging tree of an nvmod Instance: a hard-link tree of lowercased paths. Which file wins a path is asked of `nvdata-vfs`; the plan only turns that view into links. |
| [`nvmod-tools`](../../crates/nvmod-tools/) | service (4 edge files) | Runs the external tools nvmod drives: versioned contracts, schema validation of their output and the one subprocess runner. |

Not crates:

- [`catalogue/nvmod/`](../../catalogue/nvmod/): The feature catalogue that tally reads. Its PE and BSA reading items moved to [`catalogue/nvdata/`](../../catalogue/nvdata/).
- `schemas/` folders inside the crates that own the documents: `nvmod-core` (Instance and Profile), `nvmod-api` (profile list), `nvmod-downloads`, `nvmod-install` (FOMOD events and answers) and `nvmod-plugins`; `nvmod-tools/schemas/pinned/` holds the pinned copies of other producers' schemas, with their `SHA256SUMS`.
- `fuzz/nvmod/` also holds the targets `rule_set_parse` and `picks_parse` of `nvmod-assets`.
- [`notices/nvmod-rs/`](../../notices/nvmod-rs/): The mark that the schema files are ported from `nvmod-rs` (the JSON files cannot carry one).
- [`fuzz/nvmod/`](../../fuzz/nvmod/): The fuzz workspace for the component's parsers (its own package, outside the workspaces).

The crates of `nvmod-rs` are here, sorted by role: `nvmod-core`, `nvmod-catalog` and `nvmod-assets` are domain crates, `nvmod-api` is a service, `nvmod-cli` is the app and `nvmod-testkit` the testkit; the rest are services whose input and output sits in the edge files named in their manifests. `fuzz/nvmod/` is the fuzz harness. Five crates took the names of [docs/PLAN.md](../PLAN.md): `nvmod-stage` is `nvmod-deploy`, `nvmod-loadorder` is `nvmod-sort`, `nvmod-runlog` is now `nvdiag-log` of the diagnostics component (ADR 0046, [nvdiag](nvdiag.md); it is used by `nvmod-runner` and `nvmod-cli`), `nvmod-import` is `nvmod-mo2` (which also took the Mod Organizer 2 readers of `nvmod-formats`, deleted when its general readers went to `nvdata-ini`, `nvdata-fos`, `nvdata-text`, `nvdata-loadorder`, `nvdata-esm` and `nvdata-vfs`), `nvmod-run` is `nvmod-plan` and `nvmod-modinstall` is `nvmod-install`. The crates the plan merges, splits or moves to `nvdata`, `nvbase` or `nvplay` stay as they are; each README says what would move under `## To tighten`. See [docs/where-things-go.md](../where-things-go.md).

## Documents of `nvmod-rs`

Brought from the `nvmod-rs` repository with their text ([`docs/components/nvmod/`](nvmod/)); links and paths that named the old layout were changed. [README](nvmod/README.md), [overview](nvmod/OVERVIEW.md), [usage](nvmod/USAGE.md), [NVSE usage](nvmod/nvse-usage.md), [modded run](nvmod/modded-run.md), [doctor readiness](nvmod/doctor-readiness.md), [tests](nvmod/TESTING.md), the [release test](nvmod/RELEASE-TEST.md), [decision records](nvmod/decisions/README.md), the [old decision list](nvmod/decisions/DECISIONS-before-monorepo.md) and the [changelog before the monorepo](nvmod/CHANGELOG-before-monorepo.md).

## Tests

```
cargo nextest run --locked -p nvmod-core -p nvmod-api -p nvmod-assets -p nvmod-cli -p nvmod-testkit -p nvmod-backup -p nvmod-catalog -p nvmod-conflicts -p nvmod-doctor -p nvmod-downloads -p nvmod-mo2 -p nvmod-instance -p nvmod-journal -p nvmod-sort -p nvmod-install -p nvmod-plugins -p nvmod-profile -p nvmod-plan -p nvmod-runner -p nvmod-saves -p nvmod-deploy -p nvmod-tools
```

`nvmod-runner` owns `std::process::Command`; its test `no_command_elsewhere` walks every other crate of this component.

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).

## One source of file precedence

Every winner of a file path between mod folders, the Overwrite folder and archives is decided in `nvdata-vfs` (plan section 8.6, ADR 0054 point 5). `nvmod-conflicts` (the report, the tree, the archive axes), `nvmod-deploy` (the Staging plan), `nvmod-plugins` and `nvmod-doctor` ask it; none keeps a winner rule of its own, and `nvmod-core` has no file index any more. What stays outside is only which files a source provides (a disabled Mod is not a source; `meta.ini`, `.mohidden` files and the `.nvmod` folder are not game files) and what is done with the answer (links, rows, findings). Generated Mods are pinned above ranks and picks, and their archives above the loose files of the others, through `VfsBuilder::pin_on_top`. `nvmod-assets::resolve` still orders the copies of a group for the groups view; `crates/nvmod-assets/tests/agree_with_vfs.rs` holds it to the VFS.

The agreement tests of the switch (`vfs_of` against the file index, the plan against the first plan) were held with the old code as the oracle over generated worlds, and the oracle was then removed. Measured on an extreme world, 300 Mods with 5 000 files each over 50 000 paths (1.5 million copies), in a test build, median of three runs, before the switch and after: the conflict analysis 0.77 s and 600 MB peak before, 1.09 s and 850 MB after; the virtual Data tree 0.48 s before, 0.76 s after; the Staging plan 1.21 s and 240 MB before, 0.77 to 1.0 s and 580 MB after. The VFS keeps every copy of every path in order (the ordered list of copies is what the conflict view and the picks need), where the old plan kept only the winner, so the plan holds more memory; the conflict view pays about a third more time for the same list. Paths are folded in one pass and one string, and the lists are handed over by move, which is what brought the plan below its old time. The owner accepted this cost on 2026-12-15. It was tuned on 2026-12-25 (#14): on the same extreme world the conflict view went from 1.5 s and 679 MiB peak to 0.7 s and 284 MiB, the virtual Data tree from 0.9 s and 395 MiB to 0.6 s and 282 MiB (release builds), and the Staging plan from 1.4 s and 467 MiB to 0.9 s and 280 MiB (test builds). The lists of files move into the view and from there into the report, one hash map that is sorted at the end takes the place of a sorted map for each source, and the plan puts a full path together for the winner alone. `cargo xtask bench` times the conflict view and the staging plan on a large synthetic mod set, so a later change can be compared with these numbers on one machine. A first run with the default world (100 mods of 2,000 files over 20,000 paths, one run, release build, a development laptop while other builds ran) gave the conflict view in 14.1 s and `stage --full` in 29.8 s; these include the start of the command, reading the folders and, for `stage`, writing the links.
