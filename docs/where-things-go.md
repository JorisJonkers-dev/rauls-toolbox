# Where things go

This repository replaces `rauls-trusty-toolbox` and the component repositories it pulled in as
submodules. Their code is **not here yet**. It arrives in phase 7 of [PLAN.md](PLAN.md), one
family at a time, each file with a ledger entry. Until then the old repositories keep working.

This page says where each old thing will live, so nobody has to guess.

## Old repositories

| Old repository | What it does | New home | Arrives |
| --- | --- | --- | --- |
| `rauls-trusty-toolbox` | The Raul app: CLI, GUI, setup pipeline, benchmarks | `crates/raul`, `crates/raul-*` | Phase 7 |
| `nvmod-rs` | Mod installs, deployment, conflicts, doctor | `crates/nvmod-*` | Seeded (ledger `ports/ledger/nvmod-rs/`) |
| `loot-core`, `loot-api`, `loot-cli` | Load-order sorting, masterlist | `crates/loot-core`, `crates/loot-api`; the program is gone | Domain, service |
| `lodwright-rs` | LOD generation | `crates/lodwright-*` | Seeded (ledger `ports/ledger/lodwright-rs/`) |
| `ttwright-rs` | Tale of Two Wastelands builds | `crates/ttwright-*` | Seeded (ledger `ports/ledger/ttwright-rs/`) |
| `tally` | Feature catalogue and progress reports | `crates/tally` | Seeded (ledger `ports/ledger/tally/`) |
| `nv-rs` (the owner's fork) | An engine built by translation | Not moved. Raul can install its releases as an optional engine. Only its original, non-translated code may be ported. | Phase 6 onward |

## Parts that merge

Several old crates did the same job. Each job gets one crate, shared by everything.

| Job | Old places | New crate |
| --- | --- | --- |
| Read a plugin header | `lodwright-plugin-meta`, loot-rs `plugin.rs`, nv-rs `esm` | `nvdata-esm` (`read_header`, one reader with the choices of its callers; modules `loot_records`, `lod_stub`) |
| Read an archive | `nvmod-bsa`, `lodwright-assets`, nv-rs `bsa`, loot-rs `archives.rs` | `nvdata-bsa` (modules `lod_reader`, `lod_writer`, `lod_extract`, `sorter_index`, and later `installer_archive` are in; not merged yet) |
| Meshes and textures | `lodwright-nif`, `lodwright-dds` | `nvdata-nif`, `nvdata-dds` |
| Inspect an executable | `nvmod-pe`, loot-rs `exe_version.rs` | `nvdata-pe` (`inspect`; the strict version block of loot is `version_block`) |
| Decide which file wins | `lodwright-assets` resolver, deployment logic in nvmod | `nvdata-vfs` (module `lod_resolve` is in; not merged yet) |
| Load-order list files | Part of `nvmod-loadorder` | `nvdata-loadorder`; sorting moves to `nvmod-sort` |
| Run another program | `raul-runner` | `nvbase-process` |
| The shape of a job | `nvmod-api`, `lodwright-api` | `nvbase-jobs` |
| Test fixtures | `nvmod-testkit`, `lodwright-testkit` | One testkit per family, for example `nvdata-testkit`. Generators of game-format files (PE, BSA, plugin, save) and temporary folders live in `nvdata-testkit`; `nvmod-testkit` keeps what is about mod management |

## Player commands

The old programs are gone. Players have one program, and [raul-commands.md](features/raul-commands.md) lists its commands:

| Was | Is now |
| --- | --- |
| The programs of nvmod and of the old toolbox | `raul`, one command per job |
| Sorting with loot-rs | `raul sort`, `raul sort check` |
| lodwright | `raul lod` |
| ttwright | `raul ttw` |

## The layout

Every crate is one folder, named like its package, flat under `crates/` (`engine/crates/` for
the engine workspace). A **component** is the set of crates that share a name prefix; it is not a
folder ([ADR 0047](adr/0047-flat-crates-folder.md), which replaces the layout of
[ADR 0045](adr/0045-components-share-one-shape.md)). Each component has one overview in
[components/](components/README.md).

```
crates/<package-name>/          one crate each: nvmod-core, loot-api, raul, ...
engine/crates/<package-name>/   one crate each: nvengine, nvengine-app, ...
catalogue/<product>/            feature catalogues, not crates
fuzz/<component>/               fuzz workspaces of several crates, not crates
python/                         the library for Python, a workspace of its own
notices/<source>/               licence notices and provenance, plain files
docs/components/<component>.md  the overview of a component
docs/features/<feature>.md      what a feature does and how to use it; changed with the feature
```

| Family | Prefixes | Holds |
| --- | --- | --- |
| Kernel | `nvbase-`, `nvdata-`, `nvplay-`, `nvsim-` (and `nvdiag-` later) | What everything else builds on. Never Bevy, never a GPU. |
| Mod tools | `nvmod-`, `loot-`, `lodwright-`, `ttwright-` `tally`, `tally-` | Mod tools. They may depend on the kernel only. |
| Apps | `raul`, `raul-` | The program players run. |
| Development | `nvdev-` | Development tooling. Never shipped. |
| Engine | `nvengine`, `nvengine-` | In the engine workspace, `engine/crates/`. |

Where a thing goes:

| Thing | Folder |
| --- | --- |
| A crate | `crates/<package-name>/`, or `engine/crates/<package-name>/` for an engine crate. `cargo xtask lint` checks it. |
| A feature catalogue, read by tally | `catalogue/<product>/<area>/<group>.toml`, with reference lists in `ref/*.tsv` pinned in `sources.toml`. Reference lists come from public sources only: the GECK wiki, the documented interfaces of the script extenders, and observation of the running game. Never a name from decompiled code or debug symbols (copyright rule 6). |
| The JSON schema of a contract | `crates/<component>-contract/schemas/`. The producer of a contract owns its schema. Every contract carries an integer `schema_version`; a reader accepts the version it knows and the one before, and refuses a newer one. Pinned copies of another producer's schemas: `crates/<consumer>/schemas/pinned/<producer>/`. |
| A fuzz target | `crates/<package>/fuzz/fuzz_targets/` for one crate, `fuzz/<component>/fuzz_targets/` for several: each fuzz workspace is its own workspace, outside the Cargo workspaces. |
| Licence notices and provenance | `notices/<source>/`, plain files; a notice of one crate only may sit in that crate |
| A scenario or setting | `registry/` |

A component is created by the change that brings its first caller. The names in section 8.3 of
[PLAN.md](PLAN.md) are reserved, not created.

## What is here today

| Folder | State |
| --- | --- |
| `crates/nvbase-*`, `crates/nvdata-*`, `crates/nvplay-*`, `crates/nvsim-*`, `crates/raul`, `crates/raul-*`, `crates/nvdev-*` | First small crates, each with tests |
| `crates/nvmod-*` | The `nvmod-*` crates, seeded (with `catalogue/nvmod/`, `fuzz/nvmod/`, and the schemas and pinned copies of other producers' schemas inside the crates that read them) |
| `crates/loot-*` | `loot-core`, `loot-api` and `loot-testkit`, with `catalogue/loot/` and `fuzz/loot/` |
| `crates/lodwright-*` | The `lodwright-*` crates, with `catalogue/lodwright/`, `fuzz/lodwright/` and `notices/lodwright-rs/`, all seeded |
| `crates/ttwright-*` | The `ttwright-*` crates, with `catalogue/ttwright/` and `fuzz/ttwright/`, all seeded |
| `crates/tally` | The `tally` library (run as `cargo xtask tally`), with `catalogue/tally/` and `notices/tally/`, seeded |
| `engine/` | Its own workspace, crates in `engine/crates/`: the engine, the app, the systest crate and the three modding crates ([extension-points.md](extension-points.md)) |
| `xtask/` | The guards and repository checks |
