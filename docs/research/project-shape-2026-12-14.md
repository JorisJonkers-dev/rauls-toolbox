# One shape for every component

Date: 2026-12-14. Status: design note for [ADR 0045](../adr/0045-components-share-one-shape.md)
(Proposed). Nothing in this note is carried out yet. It is written so that each step of
section 8 can be done as one change by someone who has read only this note,
[architecture.md](../architecture.md) and [testing.md](../testing.md).

The owner asked for this on 2026-12-14: every project follows the same structure; no flat
`lodwright-*` folders next to a single `loot-rs`; one folder per project; a shared pattern for
architecture and tests; more of the other projects taken in, each with its licence attached, and
not only under GPL-3.0.

What was read for this note: the trees and manifests of `loot-rs` (52dfb39), `lodwright-rs`
(683044e), `ttwright-rs` (4316ba5), `nvmod-rs` (141f52e) and `rauls-trusty-toolbox`; the root
listings, manifests and licence files of every tier A, B and mixed source through the GitHub
API; this repository at `3e16c92`. Section 10 lists what was not verified.

## 1. Words

- **Component**: one folder that holds everything of one named part of the project: its crates,
  its catalogue, its schemas, its fuzz targets, its notices and its documents. The old toolbox
  already used this word for nvmod, loot, lodwright and ttwright. "Project" stays the word for
  the whole of `rauls-toolbox`, and "product" stays Raul or the engine.
- **Group**: a top-level folder that holds components of one kind.
- A component has one **kind**: `tool` (has its own program and can be used alone), `library`
  (crates other components link; no program of its own) or `app` (a product's program).

The family of plan 8.1 does not go away. A family is the name prefix and the dependency rule; a
component is the folder. Every component belongs to exactly one family, and for the four shared
families the two are the same thing.

## 2. Layout

### 2.1 Groups

| Group | Components | Kind | Family |
| --- | --- | --- | --- |
| `kernel/` | `nvbase`, `nvdata`, `nvplay`, `nvsim` | library | the family of the same name |
| `mods/` | `loot`, `lodwright`, `ttwright`, `nvmod` | tool | Tools, Tools, Tools, Mod |
| `apps/` | `raul` | app | Raul |
| `dev/` | `lab`, `tally` | tool | Dev, Tools |
| `engine/` (own workspace) | `app`, `client`, `modding`, `net`, `ffi` | app, library | Engine |

`xtask/`, `workspace-hack/`, `ports/`, `specs/`, `registry/`, `testdata/`, `docs/`, `.agents/`
and `.github/` stay where they are: they belong to the repository, not to one component.

"In mods" is read as the group `mods/`: the tools that work on a player's mods and game data.
`nvmod`, the mod manager's library, sits there with the three tools it drives. The engine's
folder `engine/mods/` (the code-mod host) is renamed `engine/modding/`, so that `mods` means one
thing.

This replaces `crates/<family>/<package>/`, `tools/<package>/`, the top-level `catalogue/` and
the top-level `schemas/` of plan section 9. The folder is still named like the package, one
level deeper: `<group>/<component>/crates/<package>/`.

### 2.2 Inside a component

> Changed on 2026-12-14 by the owner's answer: crate folders are named by role
> (`<component>/core`, `/api`, `/adapters/<system>`, `/parts/<concern>`), not
> `crates/<package>/`. The amendment in [ADR 0045](../adr/0045-components-share-one-shape.md)
> is the rule; read the trees below with that change. A component `kernel/nvdiag` was added the
> same day ([ADR 0046](../adr/0046-one-component-for-diagnostics.md)).

Every component has the same folders. A folder that would be empty is left out; a folder that
exists has the meaning below and no other.

```
<group>/<component>/
  README.md          what it is, its crates with their roles, how to run its tests
  component.toml     name, kind, family, the program it builds, its licence expression
  crates/
    <component>-core/        one folder per package, named like the package
    <component>-.../
  catalogue/         the tally catalogue of this component
  schemas/           the contracts this component produces: <name>.v<N>.json
    pinned/<producer>/       copies of the contracts it reads, with SHA256SUMS
  fuzz/              one fuzz workspace: Cargo.toml, fuzz_targets/, seeds/
  notices/           licence and credit files that came with ported code
    <source>/        one folder per source, files as the ledger names them
  docs/              documents about this component only
```

Why these sit inside the component and not in central folders:

- **One change, one area.** Today a change to a tool's code, its schema and its catalogue entry
  touches three areas and needs the label `cross-cutting`. Inside the component it is one area.
- **A component can be lifted out.** `josh` can split one folder with its history (plan
  decision 11). That only works if everything of the component is under that folder.
- **The producer owns its schema** (plan 8.2, rule 9). The folder shows who the producer is.
- **Central folders become lists.** A top-level `catalogue/` or `schemas/` gains one folder per
  component, which is the hand-kept list the plan forbids.

What stays central: ADRs (`docs/adr/`), specs of game behaviour (`specs/`), the ledger
(`ports/`), and the texts of the licences (`LICENSES/`, section 6).

`component.toml` is one small file per component, so adding a component edits no shared file:

```toml
name = "lodwright"
kind = "tool"
family = "tools"
program = "lodwright"                       # left out for a library
license = "GPL-3.0-only AND MPL-2.0"        # checked against the crates, section 6
```

### 2.3 The trees

Target trees. The crate lists are the targets of section 3, not what is there today.

```
mods/loot/
  README.md  component.toml
  crates/
    loot-core/        domain    masterlist model, conditions, groups, the sort
    loot-contract/    contract  the sort result document
    loot-api/         service   load, environment, the sort job
    loot-cli/         app       builds the program `loot-rs`
    loot-testkit/     testkit   synthetic load orders and masterlists
  catalogue/  schemas/  fuzz/  notices/

mods/lodwright/
  README.md  component.toml
  crates/
    lodwright-core/      domain    terrain, objects, trees, atlas rules
    lodwright-contract/  contract  request, plan, manifest, result, events
    lodwright-gen/       service   generation and verification
    lodwright-api/       service   the jobs Raul and the CLI call
    lodwright-cli/       app       builds the program `lodwright`
    lodwright-testkit/   testkit
  catalogue/  schemas/  fuzz/  notices/ (provenance/, xedit/)

mods/ttwright/
  README.md  component.toml
  crates/
    ttwright-core/      domain    package model, manifest, the install plan
    ttwright-contract/  contract  contracts, events, result
    ttwright-api/       service   preflight, install, resume, journal
    ttwright-media/     adapter   audio and texture processing
    ttwright-cli/       app       builds the program `ttwright`
    ttwright-testkit/   testkit
  catalogue/  schemas/  fuzz/  notices/ (ORIGIN.md, upstream LICENSE)

mods/nvmod/
  README.md  component.toml
  crates/
    nvmod-core/  nvmod-contract/  nvmod-api/  nvmod-cli/  nvmod-testkit/
    nvmod-instance/  nvmod-profile/  nvmod-install/  nvmod-archive/
    nvmod-downloads/  nvmod-deploy/  nvmod-conflicts/  nvmod-sort/
    nvmod-saves/  nvmod-backup/  nvmod-journal/  nvmod-mo2/
    nvmod-catalog/  nvmod-doctor/  nvmod-plan/  nvmod-runlog/
  catalogue/  schemas/ (pinned/loot/, pinned/lodwright/)  fuzz/  notices/  data/

kernel/nvdata/
  README.md  component.toml
  crates/
    nvdata-esm/  nvdata-bsa/  nvdata-nif/  nvdata-dds/  nvdata-pe/  nvdata-ini/
    nvdata-loadorder/  nvdata-script/  nvdata-vfs/  nvdata-testkit/
  fuzz/  notices/

engine/modding/
  README.md  component.toml
  crates/
    nvengine-modsdk/     contract
    nvengine-codemod/    service
    nvengine-extenders/  adapter
  schemas/ (the WIT files)  notices/
```

A library component such as `nvdata` names its crates by concern (`-esm`, `-bsa`), because each
crate is one format and other components link them one by one. A tool or app component names
its crates by role (`-core`, `-api`, `-cli`), because its parts are layers of one thing.

## 3. The crate set

### 3.1 The rule

| Crate | Role | When it exists |
| --- | --- | --- |
| `<c>-core` | domain | Always, for a tool or an app |
| `<c>-contract` | contract | When a document of this component is read by another program or kept on disk |
| `<c>-api` | service | When another component, or two drivers, call it in process. Jobs use the shape of `nvbase-jobs` |
| `<c>-<system>` | adapter | When it binds one outside system: archives, a database, the network, a codec, a process |
| `<c>-cli` | app | When the component has its own program. It parses arguments, wires adapters and calls `-api` |
| `<c>-testkit` | testkit | When its tests need generated fixtures that two crates share |
| `<c>-systest` | support | When a test must cross two or more crates of the component and cannot live in one of them |
| `<c>-<concern>` | domain or service | Only where a part is large and has callers of its own (`lodwright-gen`, `nvmod-install`) |

- **No crate without a caller** (plan 8.2, rule 5) still decides. The table says what a crate
  is called when it exists, not that all of them must exist.
- The `-cli` crate has the role `app`. A small tool does not need a separate driver library and
  a wiring binary; `raul-cli` and `raul` keep both because the GUI and the CLI share commands.
- Other components use only `-api` and `-contract` of a tool (plan 8.2, rule 4). `xtask deps`
  can check that by name.
- A reader of a game file format never lives in a tool. It lives in `nvdata`.
- A component that has a `-contract` crate has a `schemas/` folder, and the reverse.

### 3.2 loot: one crate becomes five

Today: one package `loot-rs`, 21,076 lines in `src/` (about 9,300 of them in `*_tests.rs`
files), a library and a binary in one. Of its 27 non-test source files, 10 do input or output:
`api.rs`, `archives.rs`, `cli.rs`, `env.rs`, `exe_version.rs`, `load.rs`, `main.rs`,
`plugin.rs`, `records.rs`, `validate.rs`.

| Today (`src/`) | Target | Role | Note |
| --- | --- | --- | --- |
| `metadata.rs`, `condition.rs`, `sort.rs`, `sort/*`, `version.rs`, `overlap.rs`, `explain.rs`, `check.rs`, `parallel.rs`, `sha1.rs`, the rules in `validate.rs` | `loot-core` | domain | Takes parsed values and bytes. The file reads in `validate.rs` move to `loot-api` |
| `api_serde.rs` and the JSON form of the sort result | `loot-contract` | contract | The schema is published in `mods/loot/schemas/`; nvmod pins it |
| `api.rs`, `load.rs`, `env.rs` | `loot-api` | service | Edge files: `load.rs`, `env.rs`. `api.rs` (2,562 lines) is split while it moves |
| `cli.rs`, `render.rs`, `main.rs` | `loot-cli` | app | The program keeps the name `loot-rs` |
| `tests/common/`, `examples/synth_data.rs` | `loot-testkit` | testkit | |
| `plugin.rs`, `records.rs` | `nvdata-esm` | domain | Only behind the libloot oracle (plan 8.8). Until then a module of `loot-core` that takes bytes |
| `archives.rs` | `nvdata-bsa` | domain | Same |
| `exe_version.rs` | `nvdata-pe` | domain | Merges with `nvmod-pe` |

The package name `loot-rs` on crates.io keeps its released versions and gets no new ones (plan
8.9). Inside the repository nothing is published, so the split needs no release.

### 3.3 lodwright: ten crates become six

| Today | Lines in `src/` | Files with I/O | Target | Role |
| --- | --- | --- | --- | --- |
| `lodwright-core` | 10,597 | 0 of 23 | `lodwright-core` | domain |
| `lodwright-contract` | 3,596 | 1 of 11 | `lodwright-contract` | contract; the one file that reads moves to `-api` |
| `lodwright-gen` | 11,646 | 7 of 21 | `lodwright-gen` | service; the 7 files become its edge and shrink |
| `lodwright-api` | 5,083 | 9 of 12 | `lodwright-api` | service; takes the job shape from `nvbase-jobs` |
| `lodwright-cli` | 2,410 | 8 of 9 | `lodwright-cli` | app |
| `lodwright-testkit` | 1,849 | 1 of 11 | `lodwright-testkit` | testkit |
| `lodwright-dds` | 1,514 | 0 of 6 | `nvdata-dds` | domain |
| `lodwright-nif` | 3,508 | 0 of 7 | `nvdata-nif` | domain |
| `lodwright-plugin-meta` | 103 | 0 of 1 | `nvdata-esm` | domain |
| `lodwright-assets` | 2,625 | 1 of 8 | `nvdata-bsa` (archive reader and writer) and `nvdata-vfs` (the resolver) | domain, service |

`lodwright-core` is already clean: no file of it does input or output.

### 3.4 ttwright: four crates become six

`ttwright-core` holds 12,115 lines in 47 files; 26 of them do input or output, and it links
`rusqlite`, `rayon` and `walkdir`. Three files use `unsafe`. Its own folders already show the
split:

| Today (`ttwright-core/src/`) | Target | Role |
| --- | --- | --- |
| `models/` (asset, config, manifest), the planning parts of `services/install/` | `ttwright-core` | domain |
| `app/` (install runner, preflight, journal, progress, cancel, locations), `api.rs`, the rest of `services/install/` | `ttwright-api` | service; file access in named edge files |
| `services/processing/` (audio and the rest), `services/runtime/` | `ttwright-media` | adapter; the `unsafe` code lives here and its README says why |
| `services/archive/` | `nvdata-bsa` | domain; until the merge, a module of `ttwright-api` |
| `ttwright-contract` (1,171 lines, no I/O) | `ttwright-contract` | contract |
| `ttwright-cli` (827 lines) | `ttwright-cli` | app |
| `ttwright-testkit` (540 lines) | `ttwright-testkit` | testkit |

The module names were read; the bodies were not read in full. Where `rusqlite` is used decides
whether a second adapter (`ttwright-store`) is needed; that is found in the sorting Task.

### 3.5 nvmod: twenty-five crates become twenty-one, five leave

| Today | Lines | I/O files | Target | Role | Note |
| --- | --- | --- | --- | --- | --- |
| `nvmod-core` | 1,315 | 4 of 7 | `nvmod-core` | domain | The file index and schema stay; the reads move to `-instance` |
| (schema in `nvmod-core`, `schemas/`) | | | `nvmod-contract` | contract | New crate with a caller: Raul and the CLI read these documents |
| `nvmod-api` | 4,861 | 4 of 24 | `nvmod-api` | service | |
| `nvmod-cli` | 6,966 | 8 of 32 | `nvmod-cli` | app | |
| `nvmod-testkit` | 2,364 | 7 of 12 | `nvmod-testkit` | testkit | PE generators move to `nvdata-testkit` |
| `nvmod-instance` | 917 | 3 of 6 | `nvmod-instance` | service | Storefront detection moves to `nvplay-install` |
| `nvmod-profile` | 1,578 | 5 of 6 | `nvmod-profile` | service | Placing files in a Wine prefix is dropped (decisions 57, 58) |
| `nvmod-plugins` | 757 | 1 of 1 | `nvmod-profile` | service | Merged: it edits the plugin list of a profile |
| `nvmod-modinstall` | 8,231 | 8 of 12 | `nvmod-install` and `nvmod-archive` | service, adapter | FOMOD rules are the service; `zip` and `sevenz-rust` are the adapter |
| `nvmod-downloads` | 939 | 4 of 4 | `nvmod-downloads` | service | |
| `nvmod-stage` | 1,655 | 7 of 8 | `nvmod-deploy` | adapter | Plan 8.3 name. It writes the view of `nvdata-vfs` to disk |
| `nvmod-conflicts` | 1,106 | 1 of 2 | `nvmod-conflicts` | domain | Takes winners from `nvdata-vfs` |
| `nvmod-loadorder` | 644 | 1 of 1 | `nvmod-sort` | service | Calls `loot-api`. The list model goes to `nvdata-loadorder` |
| `nvmod-saves` | 856 | 5 of 6 | `nvmod-saves` | service | |
| `nvmod-backup` | 1,277 | 6 of 6 | `nvmod-backup` | service | |
| `nvmod-journal` | 1,397 | 2 of 2 | `nvmod-journal` | service | |
| `nvmod-import` | 385 | 1 of 1 | `nvmod-mo2` | service | Plan 8.3 name |
| `nvmod-formats` | 2,822 | 5 of 14 | split | | `ini.rs` to `nvdata-ini`; `plugins.rs`, `lockedorder.rs` to `nvdata-loadorder`; `savegame.rs` to `nvdata-fos`; the Mod Organizer 2 readers to `nvmod-mo2`; `winpath.rs` is dropped with the Wine path |
| `nvmod-catalog` | 1,057 | 1 of 2 | `nvmod-catalog` | domain | |
| `nvmod-doctor` | 1,980 | 4 of 10 | `nvmod-doctor` | service | |
| `nvmod-run` | 1,631 | 3 of 6 | `nvmod-plan` | service | Profile to LaunchPlan. Starting a program moves to the `raul-engine-*` adapters |
| `nvmod-runlog` | 1,177 | 5 of 7 | `nvmod-runlog` | adapter | Becomes `nvbase-log` only when the engine needs the same format (plan 8.3) |
| `nvmod-bsa` | 269 | 1 of 1 | `nvdata-bsa` | domain | Leaves the component |
| `nvmod-pe` | 855 | 1 of 4 | `nvdata-pe` | domain | Leaves |
| `nvmod-runner` | 728 | 3 of 4 | `nvbase-process` | service | Leaves; merges with `raul-runner` |
| `nvmod-tools` | 2,552 | 6 of 12 | mostly removed | | Tools are called in process through their `-api`; what is left (contract validation) goes to `raul-jobs` |

Not in nvmod-rs and named by the plan: `nvmod-compat` and `nvmod-modlist` (from the old
toolbox's `raul-modlist`). They are created when their caller arrives.

## 4. What every component takes from the kernel

A component never keeps its own copy of these.

| Shared piece | Kernel crate | Copies today |
| --- | --- | --- |
| Subprocess runner | `nvbase-process` | `nvmod-runner`, `raul-runner` |
| Job shape: request, progress, cancel, outcome | `nvbase-jobs` | `nvmod-api`, `lodwright-api`, `loot-rs` `api.rs`, `ttwright-core` `app/` |
| `schema_version` rule: accept N and N-1, refuse N+1 | `nvbase-schema` | each `-contract` crate |
| Paths and OS folders | `nvbase-paths` | `nvmod-instance`, `ttwright-core` `app/locations.rs`, `loot-rs` `env.rs` |
| Plugin header and records | `nvdata-esm` | `lodwright-plugin-meta`, `loot-rs` `plugin.rs` and `records.rs` |
| Archives | `nvdata-bsa` | `nvmod-bsa`, `lodwright-assets`, `loot-rs` `archives.rs`, `ttwright-core` `services/archive/` |
| Meshes, textures | `nvdata-nif`, `nvdata-dds` | `lodwright-nif`, `lodwright-dds` |
| PE inspection | `nvdata-pe` | `nvmod-pe`, `loot-rs` `exe_version.rs` |
| INI files, `plugins.txt`, `loadorder.txt` | `nvdata-ini`, `nvdata-loadorder` | `nvmod-formats`, `loot-rs` `load.rs` |
| File precedence | `nvdata-vfs` | `lodwright-assets` resolver, `nvmod-core` file index, `nvmod-conflicts` |
| Fixture generators for those formats | `nvdata-testkit` | `nvmod-testkit`, `lodwright-testkit`, `ttwright-testkit` |

Order of the merges, smallest and least tangled first. Each is its own change, and each keeps
every test of every copy:

1. `nvbase-process` from `nvmod-runner`. One copy in the repository today; no reader is involved.
2. `nvdata-pe` from `nvmod-pe`, then `loot-rs` `exe_version.rs` moves onto it.
3. `nvdata-esm` takes `lodwright-plugin-meta` (103 lines). The loot reader moves onto it only
   behind the libloot oracle.
4. `nvdata-dds` and `nvdata-nif` from the lodwright crates: no other copy exists, so these are
   renames with their fuzz targets.
5. `nvdata-bsa`: the base is the lodwright reader and writer, because it is clean-room with a
   provenance record and is fuzzed. `nvmod-bsa` (directory only), the loot table reader and the
   ttwright archive service move onto it one by one. Each move runs the old crate's tests
   against the new reader before the old code is deleted.
6. `nvdata-ini` and `nvdata-loadorder` from `nvmod-formats`.
7. `nvdata-vfs` takes the lodwright resolver and the nvmod file index. Last, because three
   components then change which crate decides a winner.
8. `nvbase-jobs`: one component at a time moves its job types onto the shared shape.

What stays in a component: its rules (the sort, the LOD maths, the TTW plan, FOMOD), its
contracts, its program.

## 5. Tests

The same homes and levels for every component. This restates [testing.md](../testing.md) and
ADR 0026 per component; the one change is where fuzz targets and T2 tests live.

| What | Where | Level | Rule |
| --- | --- | --- | --- |
| Unit tests | In the crate, beside the code | T0 | A domain crate's tests use no file, no clock, no process |
| Crate integration | `crates/<package>/tests/*.rs` | T1 | Through the public API only, on fixtures from the component's testkit |
| Component tests | `crates/<c>-systest/tests/*.rs` | T2 | Only what crosses crates: request in, result document out, through `-api` |
| Program tests | `crates/<c>-cli/tests/*.rs` | T1 | Arguments, exit codes, `--json` output as insta snapshots |
| Contract tests, producer | `crates/<c>-contract/tests/schema.rs` | T0 | Every type serialises to a document that its schema in `schemas/` accepts; the schema file equals the one generated from the types |
| Contract tests, consumer | `schemas/pinned/<producer>/` with `SHA256SUMS`, and one test | T0 | The pinned copy has the recorded checksum; the consumer reads a sample of version N and of N-1 and refuses N+1 |
| Fuzz | `<component>/fuzz/fuzz_targets/<part>_<what>.rs` | nightly | One fuzz workspace per component. `<part>` is the crate name without the component prefix, so `nif_read.rs` belongs to `nvdata-nif` |
| Property tests | In the crate, proptest | T0 or T1 | For parsers: read(write(x)) = x; for the sort: every rule of the input holds in the output |
| Snapshots | `snapshots/` beside the test | T0 or T1 | Text output only |
| Game-data tests | `crates/<package>/tests/game_data*.rs` | T3 | nextest group `game-data`; skipped without the corpus |
| Mutation testing | nightly, per crate | report | A component's `-core` is the first to get a ratchet |
| Coverage of features | `covers(&[ids::...])` in tests; ids generated from `<component>/catalogue/` by the testkit | | ADR 0033 |

The fuzz rule changes because one fuzz workspace per crate would mean dozens of lock files. The
lint rule becomes: a crate with `parser = true` has at least one target named after it in its
component's fuzz workspace.

What each component is missing against this shape today (tests inside source files were not
counted; "no `tests/`" means no folder):

| Component | Has | Missing |
| --- | --- | --- |
| loot | 29 files in `tests/` (golden, property, limits), 9 fuzz targets, bench example | A testkit crate (helpers sit in `tests/common/`); a published schema of its sort result (only nvmod's pinned copy was found); a producer contract test; 7 fuzz seeds that the guard refused |
| lodwright | Tests in 9 of 10 crates, 15 fuzz targets in one workspace, provenance record | `parser = true` on its readers (the targets are there, the names do not tie them to a crate yet); a test in `lodwright-testkit`; its provenance check (source ids in comments against the rows), which stayed in its old `xtask`; consumer side of its contracts |
| ttwright | 3 fuzz targets, a contract crate | A `tests/` folder in `ttwright-contract` and `ttwright-testkit`; only 2 test files for the 12,115 lines of `ttwright-core`; no T2 test of install and resume on a generated package that was found |
| nvmod | 37 test files for the CLI, 9 for the API, 14 fuzz targets, pinned contracts with checksums | A `tests/` folder in 8 crates (`catalog`, `conflicts`, `core`, `import`, `instance`, `loadorder`, `plugins`, `testkit`); producer contract tests for its own schemas |
| kernel, engine | Fresh crates with tests, `nvdev-systest`, `nvengine-systest` | A fuzz workspace for `nvdata` (no reader is marked a parser yet); contract schema tests for `nvplay-contract` exist and are the model |

`nvdev-systest` stays for tests that cross components (Raul drives a tool; a tool reads a plan).

## 6. Licences

The project's own code is GPL-3.0-only. Code taken from sources arrives under MIT, Apache-2.0,
Zlib, MPL-2.0, CC0-1.0, GPL-3.0-or-later and combinations. All of these can be combined into a
work distributed under GPL-3.0. The design keeps each file under the licence its source gave it
and makes the whole provable by a check.

### 6.1 Rules

1. **Texts.** `LICENSES/<SPDX id>.txt` holds the text of every licence that any file or
   manifest in the repository names: `GPL-3.0-only`, `GPL-3.0-or-later`, `MIT`, `Apache-2.0`,
   `Zlib`, `MPL-2.0`, `CC0-1.0` to start with. The root `LICENSE` stays the GPL text.
2. **One licence line per file.** Every source file has `SPDX-License-Identifier:` in its
   first lines. A file written here says `GPL-3.0-only`. A ported file keeps the expression its
   source stated, word for word, including `OR` choices. Nobody changes a licence line of a
   ported file. This is already what `cargo xtask lint` accepts since `68dd361`.
3. **Edits follow the file.** A change to a ported file is made under that file's licence
   line. Larger additions go into a new file under `GPL-3.0-only`. This keeps every file under
   one licence and never asks who wrote which line.
4. **Files that cannot carry a line** (JSON schemas, snapshots, seeds, images) are covered by
   `licenses.toml` in their component: a table of globs and the expression that applies.
5. **Per crate.** A crate's `license` in its manifest is the `AND` of the distinct expressions
   of its files, own licence first: `GPL-3.0-only`, `GPL-3.0-only AND MPL-2.0`,
   `GPL-3.0-only AND (MIT OR Apache-2.0)`. A crate whose files are all `GPL-3.0-only` uses
   `license.workspace = true`.
6. **Per component.** `component.toml` states the `AND` over its crates. The README shows it.
7. **Notices travel with the code.** The ledger's `notices` key names the notice files of the
   source. A copy of each sits at `<component>/notices/<source>/<path as in the source>`. That
   copy matters for MIT and Zlib: the generic text in `LICENSES/` does not carry the source's
   copyright line, and the licence requires that line to be kept.
8. **Changed files say so.** Apache-2.0 (section 4b) and Zlib (clause 2) require a changed file
   to be marked as changed. A ported file whose ledger kind is `adapted` carries one line under
   its `Ported-From:` mark: `Changed for rauls-toolbox; see the ledger entry.`
9. **Apache NOTICE.** When an Apache-2.0 source has a `NOTICE` file, it is copied to
   `notices/<source>/NOTICE` and its text is included in the notices shipped with every binary.
10. **MPL-2.0 stays per file.** An MPL file stays a separate file under MPL-2.0, changes to it
    stay MPL-2.0, and no MPL code is pasted into a file with another licence line. A file that
    carries the notice "Incompatible With Secondary Licenses" is never taken.
11. **What ships.** The combined work is distributed under GPL-3.0-only. A release carries a
    `THIRD-PARTY-NOTICES` file generated at release time from the ledger, the `notices/`
    folders and the dependency tree. It is generated, so it is not committed (plan section 9).
12. **Unlicensed code is never copied.** Rule 5 of `LEGAL.md` is unchanged.

`README.md` and `LEGAL.md` then say: the project is GPL-3.0-only as a whole; some files are
under other, compatible licences, each named in the file; the texts are in `LICENSES/`; the
ledger says where every ported piece came from.

### 6.2 The check

`cargo xtask licenses check`, in the guard job of `pr.yml`:

| Rule | Example refusal |
| --- | --- |
| Every tracked file has a licence line or matches a glob in `licenses.toml` | `mods/loot/crates/loot-core/src/sort.rs: no licence line and no glob covers it` |
| Every identifier used anywhere has its text | `MPL-2.0 is used by 2 files and LICENSES/MPL-2.0.txt is missing` |
| Only identifiers on the allow-list are used | `BUSL-1.1 is not a licence this repository accepts` |
| A crate's `license` equals the `AND` of its files | `lodwright-gen states GPL-3.0-only; its files give GPL-3.0-only AND MPL-2.0` |
| A component's `license` equals the `AND` of its crates | |
| A file with a licence line other than `GPL-3.0-only` carries a `Ported-From:` mark | `kernel/nvdata/crates/nvdata-bsa/src/read.rs: MIT file without a ledger mark` |
| The licence line of a ported file equals the ledger entry's `license`, or one of its parts | |
| Every path under the ledger's `notices` exists under `notices/<source>/` | `ports/ledger/byroredux/bink2.toml names LICENSE; mods/.../notices/byroredux/LICENSE is missing` |
| An `adapted` ported file under Apache-2.0 or Zlib carries the changed line | |
| No file holds the MPL "Incompatible With Secondary Licenses" notice | |

The layout follows the REUSE convention (`LICENSES/`, one identifier per file), so the `reuse`
tool can run in the nightly job as a second opinion. The check itself lives in `xtask`, because
it also has to read the ledger.

`deny.toml` needs no new allowance: its list already holds every licence above. Two additions:
the generated `THIRD-PARTY-NOTICES` step (for example `cargo about`) in `release.yml`, and a
note that a workspace crate with a combined expression passes because every part is allowed.

### 6.3 For the legal review

- The statement that the whole is GPL-3.0-only while files keep MIT, Apache-2.0, Zlib, MPL-2.0
  and CC0-1.0 lines, and rule 3 (edits follow the file).
- Taking `GPL-3.0-or-later` code into a `GPL-3.0-only` whole, and keeping the "or later" line
  on those files.
- MPL-2.0 files inside a GPL program (MPL section 3.3) and the two tree files that follow
  xEdit's layout, already in `lodwright`.
- Sources that build on other sources: Mojave Native on NVForever, fnv-coop on nv-rs, the
  licence of the Remix API header inside the Zlib repository, the third-party parts inside
  NUMOS (MIT and Zlib texts in its `licenses/` folder) and ByroRedux (`third_party/`).
- Whether notices in `notices/` and a generated file in releases satisfy every attribution
  clause.

## 7. Taking in the other sources

Licences were read from each repository on 2026-12-14: the licence GitHub reports, and the
`license` key of the root manifest where there is one.

| Source | Stated in `ports/sources.toml` | Found | Result |
| --- | --- | --- | --- |
| NVForever, Mojave Native, NVRE, openfnv, nv-rs, fnv-coop | GPL-3.0-or-later | GitHub: GPL-3.0; manifest: `GPL-3.0-or-later` | Match |
| fnv-rewritten | MIT OR Apache-2.0 | GitHub reports Apache-2.0 only; manifest `MIT OR Apache-2.0`; both licence files present | Match; the GitHub label is incomplete |
| NUMOS | Apache-2.0 | Apache-2.0, plus `NOTICE`, `PROVENANCE.md` and a `licenses/` folder with MIT and Zlib texts of parts it contains | Match for its own code; a piece may carry another licence. Check per piece |
| ByroRedux | MIT | MIT, plus `THIRD_PARTY_NOTICES.md` and `third_party/` | Same remark |
| New-Vegas-RTX | MIT | MIT, plus `THIRD_PARTY_LICENSES.md` and `deps/` | Same remark |
| dxvk-remix, Kim2091's fork | Zlib | Zlib | Match. The header `public/include/remix/remix_c.h` exists; its own licence line was not read |
| Remix-Wrappers, forge-marketplace, claude-session-link | MIT | MIT | Match |
| Reroaded | CC0-1.0 | CC0-1.0 | Match |
| cairn | MPL-2.0 | MPL-2.0 | Match |
| tally | GPL-3.0-only | manifest `GPL-3.0-only` | Match |
| nv-rs fork | GPL-3.0-or-later | GPL-3.0; default branch is `fork`, not `main` | Match; `xtask upstream fetch` must use the right branch |

No source contradicts `ports/sources.toml`.

### 7.1 Where each source lands

Sizes are rough: small is under 2,000 lines, medium under 10,000, large above. They come from
file listings, not from counting every file.

| Source | Tier | First pieces | Lands in | Role | Kind | Size | Blocked by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| forge-marketplace, claude-session-link | A | Agent skills | `.agents/skills/` | | adapted | small | Nothing. Good first proof of the MIT path |
| openfnv | A | `xtask` lints, naming rules | `xtask/` | support | reimplementation | small | Nothing |
| NVForever | A | `nvf-signal`, `nvf-relay`, `nvf-nat`, `nvf-signal-server` | `kernel/nvsim` (`nvsim-net`: the transport seam and messages), `engine/net` (the socket code and the two servers) | domain, adapter | adapted | medium | The split between seam and socket (ADR 0044): `nvsim` does no I/O |
| NVForever | A | `fnv-codemod`, `nvforever-codemod`, the WIT files | `engine/modding` (`nvengine-codemod-wasmtime`) | adapter | adapted | medium | Wasmtime as a dependency: its own `deps` change, cargo-deny |
| NVForever | A | `fnv-script` | `kernel/nvdata` (`nvdata-script`) | domain | adapted | medium | The function catalogue's `source` rule: rows need a documented or observed source |
| NVForever | A | `fnv-vfs` | `kernel/nvdata` (`nvdata-vfs`) | service | reference, then adapted for gaps | medium | Our own crate exists; take only what it lacks, with a capture for unverified precedence cases |
| NVForever | A | `fnv-esm`, `fnv-bsa`, `fnv-nif`, `fnv-dds` | `kernel/nvdata` | domain | adapted | large | After the merges of section 4, so there is one reader to extend |
| NVForever | A | `fnv-sim`, `fnv-world`, `fnv-actor`, `fnv-ai`, `fnv-combat`, `fnv-save` | `kernel/nvsim` | domain | adapted | large | A spec per system first (plan 8.3: written from `specs/`) |
| NVForever | A | `parity-lab/` | `dev/lab` (`nvdev-parity`) | support | adapted | medium | Phase 10 |
| Mojave Native | A | Its own changes on top of NVForever: Metal and macOS build fixes, `BUILD-MAC.md` | `engine/client`, packaging | adapter | adapted | small | It carries NVForever's crates (same crate list). Take the difference only; port shared code from NVForever |
| NVRE | A | `nvre-schemas` | `kernel/nvdata` (`nvdata-records`) | domain | adapted | medium | Each field's stated confidence becomes a spec tag |
| NVRE | A | `nvre-script` (the compiler) | `kernel/nvdata` (`nvdata-script-compile`) | domain | adapted | medium | Provenance check: how it came to reproduce compiled scripts byte for byte |
| dxvk-remix | A | `remix_c.h`, `remix.h` | `engine/ffi` (`nvengine-remix-sys`) | adapter | direct | small | The header's own licence line; Windows runner |
| Kim2091/dxvk-remix | A | Nothing copied: Raul installs its release for the original game | `apps/raul` (`raul-engine-original`) | adapter | reference | | |
| NUMOS | A | Nothing copied (plan decision 50: reference only) | | | reference | | |
| fnv-rewritten | B | `fnv-jobs`, `fnv-stream`, `fnv-profile` | `engine/client`; the budget rules in `kernel/nvsim` (`nvsim-world`) | adapter, domain | adapted | small each | Reviewer's note per piece: it reads fnv\_decomp as a behaviour reference |
| ByroRedux | B | `bink2`, `binkaudio` | `kernel/nvdata` (`nvdata-bik`), played by `engine/client` (`nvengine-video`) | domain, adapter | adapted | medium | Reviewer's note; its clean-room statement for the decoder; third-party parts |
| New-Vegas-RTX | B | `INCOMPATIBLE_MODS.md` as conflict rules; `docs/fnv-api-only.md` as the design for `nvengine-render-remix` | `mods/nvmod` (`nvmod-compat` data), a spec | domain | spec | small | Reviewer's note. The C++ is not taken |
| Remix-Wrappers, Reroaded, cairn | B | Nothing | | | reference | | |
| nv-rs | mixed | Launcher: store library discovery; platform layer; packaging | `kernel/nvplay` (`nvplay-install`), release workflow | service | adapted | small each | The scan per file; the owner reviews and does not write for systems where exposed (decision 59) |
| nv-rs fork | mixed | CI, fuzz scripts, packaging | `.github/`, `release.yml` | | adapted | small | The scan |
| fnv-coop | mixed | `coop-core`, `coop-net`, `coop-session`, `coop-policy`, `coop-headless` | `kernel/nvsim` (`nvsim-coop`), `dev/lab` | domain, support | reimplementation | large | The scan; they call nv-rs's data model, so they are rewritten on `nvsim` |
| tally | A (owner) | The whole tool, one crate with `src/`, `tests/`, `catalogue/` | `dev/tally` | tool | direct | medium | Nothing; it splits like loot later |

### 7.2 The first ten

Ordered so that each one proves a path the later ones need, and the early ones are small.

1. Agent skills from forge-marketplace: proves MIT files, `notices/` and the licence check.
2. tally into `dev/tally`: unblocks catalogues and the Pages report.
3. openfnv's lints, rewritten in `xtask`: kind `reimplementation`.
4. NVForever `nvf-signal` and `nvf-relay`: game-independent, proves the seam and adapter split.
5. NVForever `nvf-nat`.
6. fnv-rewritten `fnv-jobs`: proves a dual licence and the tier B reviewer's note.
7. NVForever `fnv-script` into `nvdata-script`.
8. NVForever code-mod host on Wasmtime.
9. nv-rs store library discovery into `nvplay-install`: proves the mixed-source scan on a real
   port.
10. ByroRedux `bink2`.

The format readers of NVForever and the NVRE compiler come after the merges of section 4 and the
provenance check.

## 8. Migration

Each step is one change. "Checks" means the list in `seed-recipe` terms: fmt, clippy with
`-D warnings`, nextest, `cargo xtask lint`, `deps`, `sync-workspace --check`,
`codeowners --check`, `ledger check`, `cargo hakari verify`, `cargo deny check`, and the same
build and test in `engine/` when a path it depends on moved.

### 8.1 Prepare (one after another, on `main`)

| Step | Change | Proof | Risk |
| --- | --- | --- | --- |
| P1 | ADR 0045 accepted; plan section 9 and 8.1 edited; glossary gains Component and Group | Review | None |
| P2 | `xtask`: areas are derived from `<group>/<component>/` for the groups named in `areas.toml` (`component_groups = [...]`), next to the hand-written areas. Old paths still work | Unit tests; `lint` and `codeowners --check` pass on the old tree | Low |
| P3 | Root `Cargo.toml` members gain `kernel/*/crates/*`, `mods/*/crates/*`, `apps/*/crates/*`, `dev/*/crates/*`; `engine/Cargo.toml` gains `*/crates/*`. A glob without a match is allowed, so nothing moves yet | `cargo metadata` in both workspaces | Low |
| P4 | `xtask lint` (`check_crate_dir`) accepts both the old folder of a family and `<group>/<component>/crates/<package>`; the fuzz rule accepts a target in the component's fuzz workspace | Unit tests | Low |
| P5 | `LICENSES/`, `cargo xtask licenses check`, `licenses.toml` for existing files | The check passes on the tree, and fails on a test file without a line | Medium: files without a line turn up |

### 8.2 Move (in parallel, one worktree per component)

A move is `git mv` and path edits only. No code changes, no role changes.

| Step | Move | Path edits |
| --- | --- | --- |
| M1 | `tools/lodwright-*` to `mods/lodwright/crates/`; `tools/lodwright-fuzz` to `mods/lodwright/fuzz`; `tools/lodwright-notices` to `mods/lodwright/notices`; `catalogue/lodwright`, `schemas/lodwright` into the component | `workspace-hack` and sibling paths in manifests (one level deeper); `build.rs` of the testkit; tests that read schemas; `tally.toml` scan paths; the `home` key of each ledger entry; fuzz manifest paths |
| M2 | `tools/loot-rs` to `mods/loot/crates/loot-rs` (still one crate); its fuzz folder to `mods/loot/fuzz`; `catalogue/loot-rs` to `mods/loot/catalogue` | The same kinds of edit |
| M3 | ttwright, once its seed is on `main` | |
| M4 | nvmod, once its seed is on `main`: `crates/mod/*` to `mods/nvmod/crates/`, `data/` to `mods/nvmod/data/`, its pinned contracts to `mods/nvmod/schemas/pinned/` | |
| M5 | `crates/base`, `data`, `play`, `sim` to `kernel/<family>/crates/`; `schemas/nvplay` to `kernel/nvplay/schemas`; `crates/raul` to `apps/raul/crates/`; `dev/nvdev-*` to `dev/lab/crates/` | The engine's manifests point into the root tree: every `../../../crates/...` path in `engine/` |
| M6 | `engine/app`, `client`, `mods`, `net`, `ffi` to `engine/<component>/crates/`, with `mods` renamed `modding` | |

Why these do not collide: after P2 and P3 a move edits no shared file except the generated
`CODEOWNERS` (regenerate when merging) and the root `exclude` list (entries are removed, since a
fuzz workspace at `<component>/fuzz` is outside every member glob). `Cargo.lock` does not record
paths of workspace members, so it does not change. M5 and M6 touch the engine's manifests and
run one after the other.

Proof of each move: the checks, plus the same number of tests passing as before the move, plus
`git diff --stat -M` showing renames only outside manifests and the listed path edits.

Risk: relative paths inside tests and build scripts that were missed. They fail loudly at build
or test time.

### 8.3 Close (on `main`, after every move)

| Step | Change |
| --- | --- |
| C1 | Remove the old member globs, `tools/`, `crates/`, top-level `catalogue/` and `schemas/`; the hand-written family areas leave `areas.toml` |
| C2 | Turn on the shape check of section 9 without the old-path allowance |
| C3 | `docs/where-things-go.md`, plan section 9, READMEs |

### 8.4 Sort (in parallel, one worktree per component, after C2)

A seeded crate leaves `role = "seeded"` in a Task that changes structure and not behaviour:

1. Name its role, or split it into the target crates of section 3.
2. Move input and output into edge files or an adapter crate; put a seam where the domain
   called the outside.
3. Remove the crate-level "Seeded" allow list, or keep single allows with a reason.
4. `cargo xtask deps` and `lint` pass with the real role.
5. No test is deleted, and the number of tests passing is not lower than before.
6. The ledger entry's `home` is updated; when one piece is split over crates, the entry lists
   every home.

Order: the kernel merges of section 4 (they unblock everything), then per component:
`lodwright-core` first (already pure, so it only needs its role named), then lodwright's other
crates, loot's split, ttwright's split, nvmod crate by crate from the leaves (`catalog`,
`conflicts`, `core`) inward to `api` and `cli`.

Two components can be sorted at the same time. Two Tasks that both merge a reader into the same
`nvdata` crate cannot.

## 9. Enforcement

Checks to add to `cargo xtask`, described and not written. Each refusal names this note's rule.

| Check | Rule | Example refusal |
| --- | --- | --- |
| `lint`: component shape | Under a group, every folder is a component with `README.md` and `component.toml`. Its sub-folders are only `crates`, `catalogue`, `schemas`, `fuzz`, `notices`, `docs`, `data` | `mods/lodwright/tools/: not a folder of a component` |
| `lint`: package home | A package lives at `<group>/<component>/crates/<package>/`, and its name is the component's name or starts with the component's prefix | `mods/loot/crates/sorter: the package name must start with loot-` |
| `lint`: component file | `component.toml` has `name`, `kind`, `family`, `license`; `name` equals the folder; `program` is set when a `-cli` crate exists | `mods/ttwright/component.toml: kind is missing` |
| `deps`: role by suffix | `-core` is domain, `-contract` is contract, `-api` is service, `-cli` is app, `-testkit` is testkit, `-systest` is support. A seeded crate is exempt | `lodwright-api names the role adapter; a -api crate is a service` |
| `deps`: required crate | A component of kind `tool` or `app` has a `-core` crate, unless every crate of it is still seeded | |
| `deps`: only the front | A crate outside a tool component depends on its `-api`, `-contract` and `-testkit` only | `nvmod-sort depends on loot-core; use loot-api` |
| `deps`: family table | `Family::of` learns the prefix `loot-`; the table itself does not change | |
| `lint`: schemas | A component has `schemas/` exactly when it has a `-contract` crate. A file in `schemas/pinned/<producer>/` is listed in that folder's `SHA256SUMS` with the right sum, and `<producer>` is a component | `mods/nvmod/schemas/pinned/loot/loot-sort.v1.json: checksum differs from SHA256SUMS` |
| `lint`: fuzz | A fuzz workspace is at `<component>/fuzz/`. A crate with `parser = true` has a target `fuzz_targets/<part>_*.rs`. A target names an existing crate of the component | `nvdata-nif is a parser and mods/.../fuzz has no target named nif_*` |
| `lint`: notices | Covered by `licenses check` (section 6.2) | |
| `areas` | An area per component, derived from the folders; `areas.toml` keeps the repository-level areas and the list of groups | `kernel/nvfoo/: a component without component.toml belongs to no area` |
| `codeowners` | One line per component, generated; owner-review patterns stay as they are | |
| `affected` | A change under `<component>/schemas/` marks the producer's `-contract` crate and every component that pins the schema. A change under `catalogue/`, `docs/` or `notices/` marks nothing. A change under `fuzz/` marks the fuzz job only. `component.toml` marks the component's crates | |
| `sync-workspace` | Unchanged | |
| Member globs | Section 8.1, P3. A folder under `crates/` without a manifest is refused by Cargo itself | |

## 10. Choices for the owner

The owner answered on 2026-12-14: 1 (a), 2 (a), 3 (a), 4 (a), and for 5 one move after every
seed is on `main`, before the first port from another source (ADR 0045, plan decision 62).
The choices are kept as they were put.

1. **How far the shape goes.**
   (a) Every group: `kernel/`, `mods/`, `apps/`, `dev/` and the engine's folders (recommended:
   one rule, one check, and the engine's `mods` folder stops clashing).
   (b) Only `mods/`; the shared families stay in `crates/<family>/`.
   (c) One parent `components/` for everything, without groups.
2. **The loot crates.**
   (a) `loot-core`, `loot-contract`, `loot-api`, `loot-cli`, `loot-testkit`, program still
   `loot-rs` (recommended).
   (b) Keep `loot-rs` as the prefix: `loot-rs-core`, and so on.
   (c) Keep one crate, with roles as modules.
3. **What "not only GPL-3.0" covers.**
   (a) Code that comes in keeps its own licence; code written here stays GPL-3.0-only; the
   whole is GPL-3.0-only (recommended; it is what this note designs).
   (b) As (a), and code written here becomes GPL-3.0-or-later.
   (c) As (a), and new kernel crates with no GPL ancestry are written under a permissive
   licence so that other projects can take them. This needs the legal review and a rule for
   what counts as ancestry.
4. **Catalogue and schemas.**
   (a) Inside each component (recommended).
   (b) Central folders, as today.
5. **When to move.**
   (a) Prepare now, move each seeded component as soon as its seed is on `main`, sort after
   (recommended: moves are cheap while few things point at the paths).
   (b) Finish all seeds and the first ports in today's layout, then move everything at once.

## 11. Not verified

- Line counts are of `src/` only and include test files inside `src/`. Tests inside source
  files were not counted per crate.
- The I/O counts come from the same text marks that `cargo xtask lint` uses. They miss unusual
  calls.
- ttwright's and nvmod's source bodies were not read in full; the mappings follow crate
  descriptions, module names and dependencies.
- Whether loot-rs publishes a schema of its sort result anywhere but in its documents.
- Sizes of third-party pieces; the licence line inside single files of any source; the
  provenance of NVRE's compiler; the third-party parts inside NUMOS, ByroRedux and
  New-Vegas-RTX; the licence line of the Remix API header.
- "Only" against "or later" was read from manifests, not from every file header.
- Cargo's behaviour for a member glob that matches a folder without a manifest was reported by
  the lodwright seed (it fails); a glob that matches nothing was not tried in the engine
  workspace.
- Nothing was read from the excluded paths of the mixed sources, and no source body of nv-rs,
  its fork or fnv-coop.
