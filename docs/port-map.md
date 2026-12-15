# Port map

For every open source project in the register, this page says which pieces are worth taking, into
which crate here, under which rule, and in which order. It feeds the scoreboard in
[stopgap-engine.md](stopgap-engine.md). It ports nothing. A port still goes through the porter:
scan, decision, ledger entry, notices ([ADR 0048](adr/0048-third-party-code.md)).

The register is [`ports/sources.toml`](../ports/sources.toml). The plan for each source is in
[PLAN.md](PLAN.md) section 5. The paths of each third party are in [third-party.md](third-party.md).

## 1. How to read this map

### The rules, in five lines

1. Only tier A and tier B sources were fetched, with `cargo xtask upstream fetch`. A file was
   opened only when `cargo xtask upstream scan` said `clear`.
2. Every file of a tier B source scans as `review`. Nothing of those sources was opened. The map
   knows their file names, folder layout and sizes in kilobytes, and nothing else. They are
   marked "needs a reviewer".
3. The four licensed extender sources were read as README, licence and file names only. No
   source file was opened. Every piece is marked "needs a reviewer; likely tied to the game's
   program".
4. Tier `mixed` and tier C sources were not fetched or opened. Section 6 holds what the register
   already says.
5. A fact read from another project's code is a `[hypothesis]` until documentation or observation
   confirms it ([research-method.md](research-method.md), rung 4). No code, table of game data or
   string from a game file is copied here.

### The columns

| Column | Meaning |
| --- | --- |
| Piece | Source id and the path of the crate or module |
| Does | One line |
| Size | Files and lines (`wc`) for clear sources. Files and kilobytes of `.rs` for review sources, which were not opened |
| Tests | Count of `#[test]` and property tests. For review sources: test files by path only |
| Signals | `unsafe` count, heavy dependencies, Bevy or GPU use, 32-bit form ids, ties to another project's data layout |
| Scan | `clear`, or `review: needs a reviewer` |
| Target | An existing crate, a name reserved in PLAN 8.3, or `new: <name>` with the reason |
| Kind | `direct`, `adapted`, `reimplementation`, `spec` or `reference`, as [ports/ledger/README.md](../ports/ledger/README.md) defines them |
| Must change | What has to change to fit here: role, 64-bit ids ([ADR 0049](adr/0049-no-fixed-limit-on-plugins-and-mods.md)), no Bevy outside `nvengine-*`, error and job shapes |
| Verdict | `take first`, `take later`, `lead only` or `do not take`, with the reason |

Size classes for the order of work: S under 1k lines, M under 5k, L under 20k, XL above.

Every ported file also gets `Ported-From:` and, for third-party code, a `Port of` mark. Every
spec claim that comes from a lead is `[hypothesis]` until confirmed.

### What was surveyed, and when

Surveyed on 2026-12-14. The counts are the output of `cargo xtask upstream scan <id>`.

| Source | Tier | Licence as recorded | Commit | Clear | Review | Excluded |
| --- | --- | --- | --- | ---: | ---: | ---: |
| `nvforever` | A | GPL-3.0-or-later | `fe9e966b4c576b2809a0fd732417b2bf523808e7` | 9229 | 0 | 0 |
| `nvre` | A | GPL-3.0-or-later | `f77966517d914ec3c8956568763af9b1ff59608d` | 498 | 0 | 0 |
| `openfnv` | A | GPL-3.0-or-later | `5fdfa8bf72e95d2aa9eb9485bfa80e649bd762c4` | 305 | 0 | 0 |
| `byroredux` | B | MIT | `c9ff6783c27c72b1a17046c86aff2a42eaad93ec` | 0 | 13931 | 0 |
| `fnv-rewritten` | B | MIT OR Apache-2.0 | `d9a4adb25234b6eada54b68e3c450b881b3bb468` | 0 | 177 | 0 |
| `mojave-native` | A | GPL-3.0-or-later | `cbce608dbf0b380ebe9b5edeaec1f43ae932c957` | 1552 | 0 | 0 |
| `numos` | A | Apache-2.0 | `4496718b3cc489d51d1d59cf89062eee128662ae` | 152 | 0 | 0 |
| `new-vegas-rtx` | B | MIT | `62692b2f3fafc463a3a8489437d8653555569b5a` | 0 | 422 | 0 |
| `remix-wrappers` | B | MIT | `de44e7952d4a5be4629009921f58f65a0b41af32` | 0 | 400 | 0 |
| `dxvk-remix` | A | Zlib | `0a93259830fefeae3985f393ce10731fba05c0eb` | 2489 | 0 | 0 |
| `dxvk-remix-kim2091` (branch `fnv/dev`) | A | Zlib | `95efb239038e1d84b34924bbb8ce0d222fe597f1` | 2614 | 0 | 0 |
| `reroaded` | B | CC0-1.0 | `ce880c966d03d69bd8d5566ae8b167e47ad3fe65` | 0 | 25 | 0 |
| `cairn` | B | MPL-2.0 | `f75eb0f2e7d8b9e45acd31f70895629b380469a0` | 0 | 97 | 0 |
| `jip-ln-nvse` | B | GPL-3.0-only | `5a30ac4356ea0e93b9ff357b5031b1e420240a4d` | 0 | 134 | 0 |
| `johnnyguitar-nvse` | B | LGPL-2.1-only | `afadefb8a5d112c21745024a9a81b62a8412b06e` | 0 | 1310 | 0 |
| `anh-nvse` | B | GPL-3.0-only | `b9d79b2942b5c2d99349936915725cd43d34acc4` | 0 | 270 | 0 |
| `ui-organizer` | B | MIT | `426d96391f9e763c318ed0c3f8437ee700526a42` | 0 | 15 | 0 |
| `forge-marketplace` | A | MIT | `2aef1241f5b0583d95a214d0bbb6a618ee22fcdb` | 7 | 0 | 0 |
| `claude-session-link` | A | MIT | `f99cc40da3eec3e6ab7cab35e007ba3fb3d16e06` | 3 | 0 | 0 |

Since the survey, on 2026-12-14, the owner decided: `openfnv` is tier `mixed` (section 5 is why), and
its scan now excludes everything but its format crates and `xtask`. The tier and the clear count in the
row above are the survey's, not today's. `numos` is recorded as Apache-2.0 AND MIT, and `xedit` is a
source entry of tier B (questions 2, 3 and 4 of section 7). The extender sources `jip-ln-nvse`,
`johnnyguitar-nvse` and `anh-nvse` now exclude their vendored copies of the xNVSE source.

`wine` and `ffmpeg` were not cloned. They are huge, and the register already says what is planned
(row "Wine and FFmpeg" in section 2). No fetch failed.

A clear scan is not a licence check of everything inside. Three sources hold vendored third-party
folders that the scan counts as clear: `nvforever` (`vendor/`, `engine/vendor/`, a checked-in
Luau host in WebAssembly form), `numos` (night-sky data files and shader headers from other
authors) and `byroredux` (`third_party/`). A porter reads the licence of every folder a piece
touches.

## 2. By system

Systems follow the scoreboard in [stopgap-engine.md](stopgap-engine.md). Where two projects have
the same piece, the rows are adjacent and the verdict of the second says which is the better base.

Two facts shape every table.

- `nvforever` is the main partner. It is a large, clear, tested codebase with a clean-room
  charter: spec notes first, every claim tagged, no game files. Its crates are layered and most of
  the file-format and simulation crates carry no Bevy and no GPU. Its core crates keep form ids in
  32 bits (`FormId(u32)` in `fnv-sim`, a 255-plugin limit in the load order of `fnv-esm`, a
  `form-id = u32` type in its WIT files). Every piece from it changes to the types of
  `nvdata-resolve` as it comes in, and the port report says so.
- It has no fuzz targets and no mutation checks. Both are added here before a piece lands.

### 2.1 File formats

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-esm` (`raw`, `plugin`, `edit`, `encode`) | Lossless plugin container: records, groups, subrecords, writer that gives the same bytes back | 14 files, 4.8k lines (the four modules about 1.7k) | 57 in the crate | `unsafe` 1 (memory map in `plugin.rs`); 32-bit ids in `loadorder.rs`; deps `memmap2`, `rayon` | clear | `nvdata-esm` (exists: header and scripts only, 2.2k lines, 58 tests) | `adapted` | Memory map moves to an edge file; reads give `RawFormId`; errors and bounds as `nvbase-jobs`; add `parser = true` and fuzz target | take first: fills "Plugin container: records not yet"; its docs claim byte-for-byte rewrite and 98.1 % of 3,056,241 subrecords decoded (a status document claim, to be rerun here) |
| `nvre`: `crates/nvre-esm`, `crates/nvre-edit` | Container reader (6.3k lines); write path: encode, rewrite ids when a record moves, save as a new plugin (7.5k lines) | 9 files + 14 files | 19 + 42 | none; its `LEGAL.md` says it is built on NVForever's format crates | clear | `nvdata-esm` writer; later the editor | `lead only` for the reader, `take later` for `nvre-edit` | The write path needs `RawFormId` rewriting by `nvdata-resolve` | The reader is a descendant of the NVForever one with a third of the tests: NVForever's is the better base. `nvre-edit` has no counterpart elsewhere: take when a caller (the editor, a mod tool) exists |
| `openfnv`: `openfnv-formats-esm`, `openfnv-data` | Container reader that indexes the tree and leaves typed records to later crates; typed record views | 16 files, 2.3k lines + 16 files, 2.7k lines | 23 + 34 | `deny(unsafe_code)`; `FormId` as 32-bit raw, split into plugin and object parts | clear | none | `reference` | none | do not take: a smaller reader with fewer tests than NVForever's. Its split of a file-local id and a resolved id is the idea ADR 0049 already follows |
| `byroredux`: `crates/plugin` | Plugin reader for many games of the family | 231 files, 5.2 MB of `.rs`; 24 test files | counts not read | scope far beyond New Vegas | review: needs a reviewer | `nvdata-esm` | `reference` | | lead only: until a reviewer opens it, nothing is known of its quality |
| `fnv-rewritten`: `fnv-esm`, `fnv-records` | Reader and typed records | 11 + 15 files, 83 kB + 164 kB of `.rs` | 2 test files | | review: needs a reviewer | `nvdata-esm`, `nvdata-records` | `reference` | | lead only |
| `nvforever`: `schemas/fnv/*.json` (10 files, about 0.3 MB) and `crates/fnv-esm` `schema`, `decode` | Record layouts as data in one JSON format, decoded by a schema interpreter; each entry has a confidence tag and a note | 587 + 480 lines of code | with the crate | Layouts are re-expressed from the public definitions of xEdit (MPL-2.0), per its README; the status document claims 92 of 107 record types | clear | `nvdata-records` (reserved) | `adapted` | Keep the format; record xEdit in the register (open question 4); unions and string arrays are still missing | take first, with `nvre` below as the second layer |
| `nvre`: `schemas/{base,fnv,fo3}` and `docs/spec-notes/schema-coverage.md` | The same JSON format, layered `base`, `family`, `version`; extra files for conditions, navigation meshes, header flags, a list of known gaps; Fallout 3 differences | `fnv` 240 kB, `base` 192 kB | confidence counts in the files: 904 `documented`, 35 `observed`; none `hypothesis` | the same xEdit origin | clear | `nvdata-records` | `adapted` | Merge with the NVForever files: both use the format `fnv.schema/1` | better base for structure: the layering and the gap list fit "Fallout 3 record shapes for TTW" and the confidence counts are visible in the files. NVForever's are the wider set. Diff the two, keep one file per record |
| `nvforever`: `crates/fnv-inflate` | zlib inflate with diagnostics for missing or wrong trailers; stored-block encoder | 2 files, 475 lines | 20 | `flate2` with `zlib-rs` | clear | new: `nvdata-inflate`: esm, bsa and saves all need it | `adapted` | Job and error shapes | take first (size S): small, no unsafe, and game data holds streams with bad trailers |
| `nvre`: `crates/nvre-inflate` | The same job | 1 file, 376 lines | 7 | | clear | | | | do not take: same as above with fewer tests |
| `nvforever`: `crates/fnv-bsa` | Archive reader and writer, version 104, reads 103 | 1 file, 1.7k lines | 16 | rayon | clear | `nvdata-bsa` (exists: 4.7k lines, 91 tests, readers and a writer from the tools) | `adapted` | Compare with the seeded readers; merge planned | take later: our crate is larger and better tested. Take its claims as tests to rerun (name hashes of 15,072 files, byte-exact rewrite) |
| `openfnv`: `openfnv-formats-bsa` | Reader | 11 files, 2.0k lines | 20 | | clear | | | | do not take |
| `nvre`: `crates/bsa105`, `ba2`, `csg` | Skyrim and Fallout 4 archives | 4 + 2 + 1 files | 11 + 5 + 3 | other games | clear | none | `reference` | | do not take: not formats of this game |
| `byroredux`: `crates/bsa` | Archive reader | 37 files, 471 kB | 3 test files | | review: needs a reviewer | | `reference` | | lead only |
| `reroaded`: `source/bsa_lib`, `source/creation_lib` | Two small libraries (19 kB and 27 kB of Rust) | 2 files | none by path; a 1.4 MB test log is committed | | review: needs a reviewer | | | | do not take: the register says "Little"; nothing seen contradicts it |
| `nvforever`: `crates/fnv-nif` and `schemas/nif/*.json` | Block layouts as data, decode and re-encode, animation | 40 files, 9.4k lines | 46 | deps `fnv-util`, `serde_json` only | clear | `nvdata-nif` (exists: 4.0k lines, 57 tests, container and shape blocks) | `adapted` | Schema files move beside the crate with their confidence tags | take later: its status says all 160 block types in the game's own meshes decode and re-encode exactly (claim, to be rerun). Wanted once `nvengine-assets` needs animations |
| `nvre`: `crates/nvre-nif` | NIF reader | 10 files, 6.5k lines | 62 | multi-game block set | clear | | | | lead only: related to NVForever's, more tests per line, but for several games |
| `openfnv`: `openfnv-formats-nif` | NIF container and typed blocks, scene building | 25 files, 4.0k lines | 41 | `deny(unsafe_code)` | clear | | | | lead only: its test files (9) are a model for fixtures |
| `byroredux`: `crates/nif` | NIF reader for many games | 285 files, 4.9 MB; 52 test files | counts not read | | review: needs a reviewer | | `reference` | | lead only: the largest by far, so the most to learn, and nothing opened |
| `nvforever`: `crates/fnv-dds` | DDS header, layout checks, block decode for DXT, BC4, BC5 | 2 files, 1.95k lines | 35 | `png` | clear | `nvdata-dds` (exists: encode side, 2.5k lines, 48 tests) | `adapted` | Keep its size limit rule; decode only for tests and the mouse pointer | take first (size S): fills the decode side of the scoreboard row |
| `nvre`: `nvre-dds`; `openfnv`: `openfnv-formats-dds` | Smaller DDS readers | 715 and 655 lines | 7 and 15 | | clear | | | | do not take |
| `nvforever`: `crates/fnv-spt` | Tree files (SpeedTree) generation, curves | 5 files, 1.3k lines | 11 | field meanings are hypotheses in its own notes | clear | new: `nvdata-spt`, when `nvengine-assets` has a caller | `adapted` | | take later |
| `nvforever`: `crates/fnv-font` | Font file reader | 1 file, 731 lines | 15 | | clear | new: `nvdata-font`, when `nvengine-ui` has a caller | `adapted` | | take later |
| `byroredux`: `crates/hkx`, `xwma`, `bgsm`, `sfmaterial`, `facegen` | Physics data, xWMA audio, material and face formats | 22, 11, 9, 15, 8 files | test files: 0, 4, 1, 2, 1 | `bgsm` and `sfmaterial` belong to other games | review: needs a reviewer | `nvdata-*` when a caller exists | `reference` | | lead only |

### 2.2 File precedence and load order

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-vfs` | Case-blind, slash-blind path index over archives and loose files, precedence list, load statistics; optional contained file access | 9 files, 3.9k lines | 50 | `unsafe` 17, all in `anchored.rs` (Unix `openat2`, behind a feature) | clear | `nvdata-vfs` (exists: 2.0k lines, 44 tests) | `adapted` | The contained-file module moves to an edge file of a service; precedence follows the spec here, not its notes | take later: ours exists. Take the statistics and the contained-access feature. Its own notes call parts of the precedence order `[hypothesis]` (archive against archive, loose above archive): confirm by observation first |
| `nvforever`: `crates/fnv-install` `plugins.rs`, `mod_order.rs`, `mo2.rs` | Plugin list and mod order files, MO2 instance reading | 8 files, 4.5k lines | 83 | `unsafe` 3; ties to its own home folder layout | clear | `nvdata-loadorder`, `nvmod-mo2` | `reference` | | do not take: `nvdata-loadorder` and `nvmod-mo2` already cover these |
| `nvforever`: `crates/fnv-esm` `loadorder.rs` | Master resolution and id remapping | 245 lines | in the crate's 57 | 255-plugin limit as an error; 32-bit ids | clear | `nvdata-resolve` (exists, 64-bit) | `reference` | | do not take: ADR 0049 removes the limit. Its error cases are useful tests |

### 2.3 Form ids and record resolution

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-sim` `form.rs` | Global form id as a 32-bit value with a fast hasher for maps | 1 file | with `fnv-sim` | `FormId(pub u32)`, top byte is the plugin | clear | `nvdata-resolve` | `reference` | | do not take: all three id types exist here. The fast hasher idea is worth a measurement |
| `openfnv`: `openfnv-core` `form_id.rs` | File-local and resolved ids as different types | 464 lines in the crate | 10 | 32-bit raw | clear | `nvdata-resolve` | `reference` | | do not take: the idea is already in ADR 0049 |
| `nvforever`: `crates/fnv-world` (`index`, `placed`, `fields`, `reach`) | Record indexes and views over decoded plugins: placed references, landscape, cells | 41 files, 12.9k lines | 131 | none; tied to `fnv-esm` types | clear | `nvdata-records` and `nvsim-world` (reserved) | `adapted` | Split data views (here) from run-time state (`nvsim-world`) | take later: after records. See 2.7 |

### 2.4 Saves

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-save` `fos.rs` | Read-only reader of the original save format: header, plugin list, globals, quests, player data, inventories, many changed-form kinds; the rest kept as raw bytes | 6.2k lines in the file | in the crate's 61 | 32-bit ids inside; layout described in its spec note `save-files.md` | clear | `nvdata-fos` (exists: header and plugin list, 266 lines) | `adapted` | Ids come out as `RawFormId` and `FormKey`; fuzz target; keep unknown parts as raw bytes | take first-wave, after the scripts: the biggest gap on the scoreboard ("reader"). Layout claims enter as `[hypothesis]` until a spec confirms them |
| `nvforever`: `crates/fnv-save` `nvse.rs` | Reader of the extender's co-save container and chunk layouts that its authors measured | 871 lines | in the crate | | clear | `nvdata-fos` (module) | `adapted` | Same | take later: co-saves are part of import of old saves |
| `nvforever`: `crates/fnv-save` `lib.rs` | Its own save container (JSON body, atomic writes, backups) | 2.6k lines | in the crate | tied to its snapshot types | clear | `nvsim-save` | `reference` | | lead only: `nvsim-save` is tied to the plan digest. The atomic write and backup scheme is worth reading |
| `openfnv`: `openfnv-save` | Small save crate | 272 lines | 4 | | clear | | | | do not take |
| `byroredux`: `crates/save` | Save handling | 8 files, 200 kB | 1 test file | | review: needs a reviewer | | `reference` | | lead only |

### 2.5 Scripting: bytecode, compiler, VM, function catalogue

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-script` `decode`, `ir`, `unit`, `table`, `decompile`, `resolve` | Script units out of records, bytecode to a tree, function table loaded from data, a canonical decompiler for validation | about 2.9k lines in six files (crate: 46 files, 26k lines) | 328 in the crate; 21 test files | 2 `unsafe` in the crate; script reference lists hold raw ids | clear | `nvdata-script` (exists: catalogue rows, 674 lines, 14 tests) | `adapted` | Reference lists become `RawFormId`, resolved by the load order; function parameters typed as form, mod index or number (ADR 0049); depth limit of 128 kept | take first: the decoder is the base of the VM, the compiler and the catalogue. Here "decompile" means reading the compiled scripts that are stored in the player's own plugins, which is data (rung 2) |
| `nvforever`: `schemas/script/*.json` (`functions.json` 1.9 MB generated, `command_opcodes.json`, `notes.json`) | Function catalogue: parameters, calling reference, return type, opcode, usage counts from the shipped masters | 3 files | | The catalogue is generated from the GECK wiki and from the shipped masters. The wiki text is under a non-commercial licence; the counts come from game data | clear | `nvdata-script` catalogue data | `spec` | Regenerate here from public documentation and the player's files; never copy wiki prose or counts | lead only: use its generator's method and its function-family grouping (`core_family`, `jip_family`), not the file |
| `nvforever`: `crates/fnv-script` `compile/` | Compiler from source to bytecode, variables, reference lists; a second source language of the extender lowered to the first | 7 files, 5.3k lines | 13 in `src`, 3 test files in `tests/compile` | catalogue-driven, so new functions are data | clear | `nvdata-script-compile` (reserved) | `adapted` | Own the lexer and parser here; function table from `nvdata-script` | take first-wave: fits the decoder, the VM and the catalogue by one IR; supports the extender's second language. A downstream fork records 321 of 337 corpus inputs compiling after fixes |
| `nvre`: `crates/nvre-script` | Compiler from source to bytecode; opcode table in code; census programs | 7 files, 8.3k lines (3.8k are the table) + 54 examples | 90 | no `unsafe`; table is Rust code, not data | clear | `nvdata-script-compile` | `adapted` | Table becomes data rows of `nvdata-script` | better base on evidence, second choice on fit. Its README and `lib.rs` claim byte-exact output on 5,681 of 5,681 compilable units of the base game, Fallout 3 and the add-ons (2,576 of 2,576 for the New Vegas master). The table was paired by the shipped source/bytecode pairs, which is rung 2. The plan asks for a provenance check: this reading finds no code of the game or the editor named anywhere. Recommended: base on NVForever's compiler, and use NVRE's 100 % corpus claim as the acceptance gate (question 5) |
| `nvforever`: `crates/fnv-script` `vm.rs`, `vm/` | Interpreter over the tree, against a host trait; ticks, limits, extender families split into `anh.rs`, `itr.rs`, `jip.rs`, `quat.rs`, `route.rs` | 4.9k lines + 2.4k in `vm/` | 5 in `vm/`, 3 VM parity test files, 2 timing test files | host trait is its own `Host`; ids 32-bit | clear | `nvsim-script` (exists: 712 lines, 13 tests, function table and host) | `adapted` | Host trait re-cut to the one in `nvsim-script`; ids 64-bit; extender families become rows of the function table, not VM modules | take first-wave: the core only. Extender parts wait for 2.6 |
| `byroredux`: `crates/scripting`, `papyrus`, `pex` | Script systems for other games' languages | 312 + 12 + 23 files, 6.6 MB + 231 kB + 287 kB | test files 12, 1, 1 | other engines' script languages | review: needs a reviewer | | `reference` | | do not take: not this game's language |
| `nvre`: `crates/nvre-papyrus` | Papyrus toolchain for Skyrim and Fallout 4 | 70 files, 272k lines | 50 | other games | clear | | | | do not take: 272k lines, not this game |
| `fnv-rewritten`: `fnv-script` | Script crate | 10 files, 140 kB | 1 test file | | review: needs a reviewer | `nvsim-script` | `reference` | | lead only |

### 2.6 Extender functions

The three licensed extender repositories were read as README, licence and file names only (rule 3 in section 1). Their documentation of commands lives on a wiki that this survey did not fetch. The command groups below come from the file names. Every piece is **needs a reviewer; likely tied to the game's program**.

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `jip-ln-nvse`: `functions_jip/` (41 files), `functions_ln/` (21 files) | The JIP command groups by record type: actor, ammo, armour, auxiliary variables, body parts, casino, cell, climate, destruction data, effects, explosions, inventory, imagespace, input, land textures, lights, minimap, packages, perks, projectiles, quests, reference maps, scripts, sound, strings, texture sets, UI, utility, water, weapon, weather, worldspace; LN groups: activators, casinos, challenges, game data, gamepad, leveled lists, load screens, map markers, math, perks, races, recipes, terminals | 1.2 MB in the JIP folder, 137 kB in the LN folder (header files) | none by path | `internal/` (28 files) and `nvse/` (34 files) hold class layouts and the extender's own base; `nvse/GameRTTI_1_4_0_525.inc` is by name an address table | review: needs a reviewer; likely tied to the game's program | `nvengine-extenders` function rows | `reimplementation` after a reviewer's note, else `spec` | Per piece: no body of a game function, no class layout as code, no address | lead only: the groups give the order in which rows are added. The `nvse/` folder is the extender's own code, whose register entry (`xnvse`) is tier C: it must never be taken (question 2) |
| `johnnyguitar-nvse`: `JG/functions/` (31 files), `JG/events/` (7), `JG/misc/` | Command groups: actor values, books, dialogue, events, files, forms, Gamebryo, gameplay, math, media sets, regions, sound, terminals, UI, utility | 3.4 MB for `JG/`, of which `JG/internal/` is 1,207 files | none by path | `JG/internal/Game/Bethesda/` is a large rebuilt copy of game class layouts by its path names | review: needs a reviewer; likely tied to the game's program | `nvengine-extenders` | as above | as above | lead only: the register records LGPL-2.1-only |
| `anh-nvse`: `AnhNVSE/functions/` (7 files) | Arrays, inventory, math, misc, misc references, quests, strings: 44 functions by its README | 18 files | none | `nvse/` (187 files) and `common/` (62) are a vendored copy of the extender's own tree plus a second vendored library, each with its own licence text | review: needs a reviewer | `nvengine-extenders` | as above | as above | lead only. Its README says it needs the extender, version 6.2.3 or newer |
| `nvforever`: `crates/fnv-game` `src/nvse_*.rs` (86 files), `jip_*.rs`, `knvse_ini.rs`, `yui_ini.rs`; `crates/fnv-script` `vm/` | Its own implementations of the documented functions of xNVSE, JIP, JohnnyGuitar, AnhNVSE, ShowOff and kNVSE, with provenance notes in the code | about 48k lines in `nvse*.rs` and `jip*.rs`, 14k lines in `functions/` | 84 in those files; 3,260 in the crate | all written against its own `Game` type, which holds 302k lines in 678 files; its notes say, where it matters, that the plugin's binary, its debug file and its source were not consulted | clear | `nvengine-extenders` function rows with bodies in the crate of their domain | `reimplementation` | Bodies are rewritten against `nvsim` host traits; ids 64-bit | lead only: the best map of what mods call and in which order of use. Not a port: the bodies cannot leave `fnv-game` |
| `ui-organizer` | Merges the menu XML that several mods add | 15 files, 108 kB (`containers`, `dllmain`, `gameapi`, `utility`) | none | `gameapi` is by name a game interface | review: needs a reviewer | `nvdata-menu` | `reimplementation` | | lead only: NVForever's `fnv-ui` already holds clean-room versions of the UIO operators (see 2.12) |
| Rebuilds of tier C extenders (`xnvse`, `showoff-nvse`, `knvse`) | Interfaces rebuilt from public documentation | | | | not surveyed | `nvengine-extenders`, [specs/rebuilds/](../specs/rebuilds/README.md) | `spec` | | see section 6 |

### 2.7 Code mods (Wasm components, Luau)

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/nvforever-codemod/wit*/` (four versions, 0.1 to 0.4) and `schemas/codemod/` | The versioned interface between engine and code mods: log, game time, random numbers, gameplay hooks (damage, hit chance, barter price, experience, loot, fall damage), events, storage, UI, and larger tiers in later versions | 309 + 1,271 + 794 + 412 lines of WIT | with the host | `form-id = u32` and `u32` in 13 places of the first version. SPDX line on the files: `MIT OR Apache-2.0` | clear | `nvengine-modsdk` (exists: 49 lines) | `adapted` | `form-id` becomes `u64` from the first version (ADR 0049); our licence line GPL-3.0-only | take first-wave: the permission model and hook list are the best seed. Start from the frozen 0.1 shape and the latest version's permission names, not from all four |
| `nvforever`: `crates/fnv-codemod` `capabilities`, `manifest`, `config`, `cache`, `plan`, `runtime/` | Host: manifest with permission tokens and the API version that added each, admission, budgets per call, Wasm runtime on `wasmtime` | 95 files, 58.6k lines; `runtime/` 26.7k | 266 | `unsafe` 2; deps `wasmtime`, `naga`, `getrandom`; ties to `fnv-game`, `fnv-sim`, `fnv-save`, `fnv-script` | clear | `nvengine-codemod` (exists: 1.0k lines, 18 tests) | `adapted` | Cut the host from `fnv-game`; ids 64-bit; host runs headless without the game | take first-wave for `capabilities`, `manifest`, `plan` (about 1k lines); take later for the rest. The size of 58k lines and the number of "phase" files mean the real host is much smaller than the crate |
| `nvforever`: `crates/fnv-codemod/luau-host` and the checked-in `luau_host.wasm` | A Luau script host built as a Wasm component | 5 files, 6.7k lines | 0 | prebuilt binary in the tree, build not reproducible by its own README | clear | `nvengine-codemod` | `reference` | | do not take the binary. Build the host from source here, when Luau is wanted |
| `nvforever`: `templates/codemod-rust-template`, `examples/codemods` (17 examples), `docs/codemods/` | Templates and authoring guides | | | | clear | outside the workspaces (PLAN 8.8) | `adapted` | licence statement GPL-3.0 | take later |
| `byroredux`: `crates/mod-runtime`, `sdk` | Mod runtime and SDK | 34 + 38 files, 325 kB + 512 kB | 0 | | review: needs a reviewer | | `reference` | | lead only |

### 2.8 Simulation

The simulation crates of `nvforever` are the main asset. Each is headless and keyed on its own
32-bit `FormId`. Most depend on `fnv-sim` and `fnv-world`, so they come after those two, and after
specs exist in `specs/<system>/`. Nothing in `specs/` exists yet beyond the rebuild notes, so every
simulation port waits for its spec. The NVForever spec notes (415 files; about 5,000 `documented`,
6,300 `observed`, 3,600 `hypothesis` and 3,100 `design` tags) are leads, not facts.

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-sim` | Form store, placed references, game settings, inventory, leveled lists, clock, world as a delta over plugins, snapshots, scripted action traces | 20 files, 13.7k lines | 153 | 32-bit `FormId`; a table of built-in setting defaults whose values cite a wiki | clear | `nvsim-world`, `nvsim-inventory`, `nvsim-time` (reserved) | `adapted` | Split by system; ids 64-bit; do not take the defaults table (rule 6: values stay in specs) | take later, in slices: clock and inventory first, then leveled lists, then world |
| `nvforever`: `crates/fnv-world` (`land`, `sky`, `placed`, `index`, `grass`, `lighting`, `imposter`, `loadscreen`, `radio`) | Record views and world data: terrain, placed objects, lighting, sky and weather records | 41 files, 12.9k lines | 131 | none | clear | `nvdata-records` views, `nvsim-world` | `adapted` | Split data from run-time state | take later |
| `nvforever`: `crates/fnv-actor` | Actor records, animation selection, locomotion, head look, weapon use | 25 files, 13.0k lines | 177 | deps `fnv-nif`, `fnv-sim`, `fnv-world` | clear | `nvsim-actors` | `adapted` | | take later, after `fnv-sim` slices |
| `nvforever`: `crates/fnv-combat` | Attacks, damage, projectiles, spread, targeting, body-part damage | 23 files, 12.7k lines | 188 | tuning constants with `[hypothesis]` tags | clear | `nvsim-combat` | `adapted` | Constants move to specs with their tags | take later |
| `nvforever`: `crates/fnv-ai` and `crates/fnv-nav` | AI procedures and packages; navigation meshes, paths, doors, following | 27 files, 26.2k lines and 13 files, 9.1k lines | 417 and 130 | `fnv-ai` depends on `fnv-game`, the 302k-line crate | clear | `nvsim-ai` | `adapted` for `fnv-nav`, `lead only` for `fnv-ai` | `fnv-ai` must be cut from `fnv-game` first | `fnv-nav` take later; `fnv-ai` lead only until cut |
| `nvforever`: `crates/fnv-game` | Everything above plus quests, dialogue, crime, casino, crafting, hacking, companions: 678 files, 302k lines, 3,260 tests | 678 files, 302k lines | 3,260 | one huge crate with one `Game` type; embeds NVForever additions that the original does not have (arm wrestling, an economy, co-op rows) | clear | `nvsim-quests`, `nvsim-dialogue`, others | `spec` | | lead only: the spec notes beside it are the value. Quests and dialogue are written here from specs (section 4) |
| `nvforever`: `crates/fnv-phys`, `crates/fnv-collide` | Havok shapes as `rapier3d` bodies, characters, ragdolls, buoyancy, vehicles; collision shapes from mesh data | 41 files, 23.0k lines; 6 files, 2.7k lines | 299; 30 | `unsafe` 6; `rapier3d` (vendored copy at repo root) | clear | `nvsim-physics` (reserved, on Rapier) | `adapted` | Use the registry version of `rapier3d`, not the vendored copy | take later: after world and records |
| `nvforever`: `crates/fnv-voice` | Voice and lip-sync data lookup | 11 files, 2.8k lines | 41 | deps `fnv-game`, `fnv-sim` | clear | | | | lead only |
| `openfnv`: `openfnv-world`, `-game`, `-physics`, `-loader`, `-host` | Behaviour crates of an engine whose method reads a public decompilation | 1.7k, 1.3k, 1.3k, 0.7k, 1.9k lines | 27, 17, 21, 7, 10 | **marked material** (section 5) | clear, but marked | | | | do not take: see section 5 |
| `fnv-rewritten`: `fnv-world`, `fnv-stream`, `fnv-jobs`, `fnv-physics` | World data, streaming budgets, a job system, physics | 140 kB, 99 kB, 21 kB, 122 kB | 1 test file each (not `fnv-jobs`) | its register note says it reads a tier C source as a behaviour reference | review: needs a reviewer | `nvsim-world` budgets, `nvbase-jobs` | `reference` | | lead only: the register wants "streaming budgets" and the job system. A reviewer must also decide which files lean on the reference |
| `byroredux`: `crates/core`, `physics`, `terrain-height`, `audio` | Core data, physics, terrain | 153, 16, 8, 14 files | 2, 0, 0, 4 test files | | review: needs a reviewer | | `reference` | | lead only |

### 2.9 Co-op and networking

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/nvf-nat` | Sans-IO NAT traversal: STUN, NAT-PMP and PCP, candidate ranking, hole punching, a relay protocol, and a userspace NAT simulator for tests | 10 files, 4.3k lines | 68 + 1 test file | `unsafe` 0; dependency `sha2` only; no clock, no sockets | clear | `nvsim-net` (reserved) | `adapted` | Behind the one `Transport` trait of PLAN 8.8; add a fuzz target for the wire formats | take first-wave: the best find for co-op. Small, pure, tested on simulated NATs |
| `nvforever`: `crates/nvf-relay`, `crates/nvf-signal`, `crates/nvf-signal-server` | A player-hosted relay (sockets around the state machine); matchmaking client and wire format; the matchmaking service in-process and as a server | 3 + 7 + 3 files; 0.25k + 2.7k + 0.5k lines | 2, 27, 3 | the default service address is its own project's domain; `tungstenite` | clear | `nvsim-net`, `nvengine-relay`, `nvengine-lobby` | `adapted` | Our own service address; the relay needs no disk (PLAN 8.8) | take first-wave, right after `nvf-nat` |
| `nvforever`: `engine/nvf-coop` | Session protocol for a host and up to five guests: reliable stream, replication, host checks of what guests send, encrypted packets (`snow`), router mapping | 25 files, 16.9k lines | 234 | no Bevy and no game crate in its manifest; `igd-next`, `netdev`, `socket2`, `snow` | clear | `nvsim-coop` | `adapted` | The kinds of replicated item are tied to its quest and story rows; rewrite those against `nvsim` host traits; ids 64-bit | take later: transport and session first, replicated game state last |
| `nvforever`: `crates/fnv-game` `coop_*.rs` | Shared quests, rewards, prerequisites, uniques | about 10 files | in the crate | tied to `Game` | clear | | `spec` | | lead only |

`fnv-coop` (tier mixed) is not surveyed. PLAN 8.8 says its sync crates call into the stopgap's data
layout, and that its sync budget is a check for six players. See section 6.

### 2.10 Rendering

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `engine/nvf-assets` | Asset loading for Bevy: meshes, materials, textures, caches | 61 files, 45.3k lines | 562 | Bevy 0.20 (the version the engine workspace here uses); texture block compression crate | clear | `nvengine-assets` (reserved) | `adapted` | Sit on `nvdata-vfs` as the plan says; no vendored forks of Bevy | take later: after formats. Check which vendored Bevy changes it needs |
| `nvforever`: `engine/nvforever`, `engine/nvf-play` | The engine binary and the play layer: scenes, lighting, shadows, materials, upscalers, frame pacing, HUD, many game systems | 592 files, 462k lines; 583 files, 408k lines | 4,976; 4,365 | `unsafe` 440 (raw Vulkan, upscaler files) and 41; Bevy forks vendored under `engine/vendor` (3,735 `unsafe` in 662 files); Windows and Vulkan paths for vendor upscalers | clear | `nvengine-render` and others | `reference` | | lead only: the render passes, the frame-pacing code and the settings reference are the value, but the crate mixes game logic and drawing. Take single files by need, with ledger entries |
| `nvforever`: `engine/nvf-shader-tests`, `engine/test-fixtures` | Tests of shaders: depth invariance, sky, shadows, upscaler, slot table | 18 files, 3.6k lines | 70 | | clear | `nvengine-systest` | `adapted` | | take later: the method (a test per shader contract) is the point |
| `nvforever`: `engine/nvf-viewer` | Small mesh viewer | 3 files, 870 lines | 2 | Bevy | clear | `nvengine-assets` examples | `reference` | | lead only |
| `openfnv`: `openfnv-render` | Renderer crate on Bevy | 20 files, 4.2k lines | 34 | **marked** | clear, but marked | | | | do not take: section 5 |
| `fnv-rewritten`: `fnv-render`, `meshview` | Renderer, viewer | 266 kB; 75 kB | 1 test file | | review: needs a reviewer | | `reference` | | lead only |
| `byroredux`: `crates/renderer`, `fsr3-sys` | A Vulkan renderer; bindings to an upscaler | 304 files, 7.1 MB; 11 files | 5 test files | | review: needs a reviewer | `nvengine-render` | `reference` | | lead only |
| `new-vegas-rtx`: `src/` (160 files, 2.6 MB), `nvse_plugin/` (45), `Data/` (44 scope configurations), `docs/` | The draw-routing wrapper for the original game with the Remix runtime; its design notes (`fnv-api-only.md`, `hook-compat.md`, `INCOMPATIBLE_MODS.md`) | 422 files, of which 139 are vendored libraries | 13 test files | C++; hooks the game's program | review: needs a reviewer | `raul-engine-original` (install recipe), `nvengine-render-remix` (design only) | `spec` | | lead only: PLAN already counts on the design and the incompatible-mod list, not on the C++. A reviewer opens the three documents first |
| `remix-wrappers`: `FalloutNV-Remix-Wrapper/` (370 files, 30 MB) and four other games | Older wrappers; includes vendored Microsoft SDK headers and a prebuilt library | 400 files | 0 | binaries and third-party headers in the tree | review: needs a reviewer | | `reference` | | do not take: the register says "Reference"; superseded by `new-vegas-rtx` (older by four months) |
| `dxvk-remix` (stock): `public/include/remix/remix_c.h`, `remix.h` | The Remix C API and its C++ wrapper | 1,218 + 1,052 lines; 79 function pointer types | tests live elsewhere | The header carries the MIT permission text. Windows types included | clear | `nvengine-remix-sys` (reserved; Windows only, outside the default members) | `reference` | | do not take as the base of the bindings: the fork's header in the next row is the one the runtime accepts (question 6). Keep it as the diff against stock |
| `dxvk-remix-kim2091` (branch `fnv/dev`): same headers; `RemixApiSurface.md`, `docs/RemixApi.md`, `docs/RemixSkyAPI.md` | The runtime the wrapper needs. Its C API has 124 function pointer types and an ABI line of its own: minor version 1000, with struct type values in ranges stock Remix never uses | 1,941 + 1,220 lines | | The runtime rejects callers built against the stock header | clear | `nvengine-remix-sys` | `adapted` | Bind to this header, not the stock one | take first-wave for the render track: the generated surface page is a ready table of every type. The register's note records MIT for the header; the fork's header carries the same text. Question 6 |

### 2.11 Sky and weather, and ray tracing

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `numos`: `src/`, `include/numos/`, `shaders/numos/` (35 Slang files), `backends/vulkan/` | Physical sky: atmosphere tables (Hillaire 2020), volumetric clouds with a second layer and cirrus, aerial perspective, weather presets and blending, night sky, seeds | 19 C++ files, 39 headers, 35 shaders: 23.7k lines; `renderer.cpp` alone 5.1k | `tests/main.cpp` 1.8k lines with 299 checks | C++17, Slang, a Vulkan interface; `unsafe` access to the raw device needed in wgpu; licence is Apache-2.0 with MIT parts, and the night-sky data files are CC BY-SA 3.0 IGO (question 3) | clear | `nvengine-numos-sys` (feature gated) and `nvengine-sky` | `reference` | PLAN 8.7: a reference for the sky model until `nvengine-render` has a sky | take later, as a reference. Strong signals: a design note per pass, a host-independent core, a unit-test file. Not a dependency |
| `nvforever`: `engine/nvforever` `atmo_luts.rs`, `cloud_*` shaders, `fnv-world/src/sky.rs`; `engine/nvf-rtgi`, `nvf-rtgi-live` | Sky tables and clouds in the engine's own shaders; a CPU bounce-light solver library and its GPU side | 7.4k + 7.8k lines for the two RTGI crates | 127 + 42 | `nvf-rtgi` has no dependencies, `nvf-rtgi-live` is wgpu | clear | `nvengine-sky`, `nvengine-render` | `reference` | | lead only: the status document marks sky "partly, awaiting owner" and ray traced lighting as opt-in and off in every preset |
| `numos`: `assets/nightsky/*.bin` | Star catalogue, Milky Way, Moon, starlight data built from public catalogues | 12 MB for assets | | `stars.bin` and `moon.bin` carry free-use terms; `milkyway.bin` and `starlight_low.bin` are CC BY-SA 3.0 IGO | clear | | `reference` | | do not take the `.bin` files: rebuild them from the public catalogues with its build script when a sky needs them |

### 2.12 UI and menus

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-ui` | Menu XML reader, tile tree with traits and expressions, loading with includes and templates, pointer and key input on tiles, the operators of UI Organizer, string table | 16 files, 11.9k lines | 190 | `unsafe` 1; depends on `fnv-util` only; "No Bevy here" | clear | `nvdata-menu` (XML, strings) and `nvsim-menu` (tree, expressions, input; reserved) | `adapted` | Split in two crates; ids 64-bit where tiles hold forms | take first-wave: the menu tree is headless, and the extender's UI functions need it |
| `ui-organizer` | How several mods' menu XML merges | 15 files | | | review: needs a reviewer | `nvdata-menu` | `reimplementation` | | lead only: NVForever's `uio.rs` (878 lines) already holds clear versions of its four math operators, tagged with the observations behind them |
| `byroredux`: `crates/menuxml`, `native-ui`, `ui` | Menu XML and native UI | 16, 11, 29 files | 4, 0, 3 test files | | review: needs a reviewer | `nvdata-menu` | `reference` | | lead only |
| `nvforever`: `crates/nvf-launcher` | The launcher in egui (mod list, profiles, themes, installers) | 39 files, 34.8k lines | 369 | egui; `unsafe` 25 | clear | none | `reference` | | do not take: ADR 0052 chose a Tauri shell around the shared front end |
| `nvre`: `crates/nvre-editor` | The editor on Bevy and egui: panels, viewport, plugin order | 127 files, 42.9k lines | 298 | Bevy, egui, `unsafe` 5 | clear | the later editor | `reference` | | take later, only as a model: PLAN says the editor comes later |

### 2.13 Audio and video

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: dependencies of `engine/nvf-play` (`rodio`, a Rust port of the Opus decoder, a Bink 1 decoder crate) and `crates/fnv-world` `audio.rs`, `radio.rs` | Output through a library, record views for sound and radio | | | third-party crates with their own licences | clear | `nvengine-audio`, `nvengine-video` | `reference` | | lead only: which crates a working engine chose |
| `byroredux`: `crates/bink2`, `binkaudio`, `audio`, `video`, `xwma` | A Bink 2 video decoder and Bink audio, by its own claim of a clean-room origin; audio and video glue | 22 + 11 + 14 + 2 + 11 files; 155 kB, 22 kB, 257 kB, 76 kB, 69 kB | 2, 2, 4, 0, 4 test files | The plan counts on "a Bink 2 decoder". The names show a Bink 2 crate and an audio crate and no crate for the first version of the format. Which version the game's movies use is open (below) | review: needs a reviewer | `nvengine-video` | `reimplementation` | | lead only: ask a reviewer to open the `docs/clean-room-*` pages by name first |
| `ffmpeg` (not cloned) | The Bink video and audio decoders, as a second source | register: LGPL-2.1-or-later, tier B | | the header of every file taken is read and recorded | not surveyed | `nvengine-video` | `adapted` | | see the row below |
| Wine and FFmpeg (not cloned) | `wine` stands in for Direct3D texture functions and DirectSound mixing, LGPL-2.1-or-later, single functions with their notice, checked against recorded output; `ffmpeg` for Bink decoders | | | `docs/third-party.md` says "none yet" for both | not surveyed | `nvdata-dds` (texture conversions), `nvengine-audio` (mixing), `nvengine-video` | `adapted` | | take later: written plan only. First check by reading the player's own movie files (rung 2) which Bink version the game uses, then choose between the two decoders |
| `libvorbis` (outside this task) | The Ogg Vorbis decoder the game links | register: BSD-3-Clause, tier B | | | not surveyed | `nvengine-audio` | | | see section 6 |

### 2.14 Input

No surveyed project holds a stand-alone input crate. `nvforever` `engine/nvf-play` has controls,
bindings, controller handling and scroll-wheel script input, mixed with its play layer (lead only,
see 2.10). The input row of the scoreboard is therefore written here from specs (section 4).

### 2.15 Launcher and packaging

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `crates/fnv-install` `steam.rs`, `home_location.rs`, `reports.rs` | Finds the game, keeps the engine's own files apart from the original install, never writes into the game folder | 8 files, 4.5k lines | 83 | `unsafe` 3 | clear | `nvplay-install` (exists: 451 lines) | `adapted` | | take later: store discovery for all three systems, which `nvplay-install` still lacks. Check against `nvmod`'s own readers |
| `nvforever`: `crates/nvf-dlss-files` | Handles the vendor upscaler's files the player supplies | 12 files, 4.7k lines | 62 | `unsafe` 61 | clear | none | `reference` | | do not take: one vendor, Windows only |
| `nvforever`: `tools/release`, `.github/workflows/` (`ci`, `nightly`, `main-red`, `game-data-guard`) | Release scripts and an alarm that opens an issue when main is red | | | Python | clear | CI of this repository | `reference` | | lead only: the game-data guard and the main-red alarm are worth comparing with ours |
| `mojave-native`: `launcher/core` (Swift) | Launch plan, game data inspection, executable checks, signed update manifest, with self-tests | 4 files, 0.4k lines | self-tests file | Swift; macOS only | clear | `raul-engine-*`, `raul-update` | `reference` | | do not take: Raul is Rust. The checks it lists are a useful list |
| `new-vegas-rtx`: managed install of the runtime | Install recipe for the original game | | | | review: needs a reviewer | `raul-engine-original` | `reference` | | lead only |

### 2.16 Platform fixes (macOS, Linux)

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `mojave-native`: `engine/nvforever/src/memory_budget/mac.rs` | Memory pressure on macOS through the public dispatch source, with capacity from the system | 1 file, 278 lines | 6 | `unsafe` 8; `dispatch2`; Bevy resource type | clear | new: `nvengine-platform` (one seam for per-system memory pressure and frame pacing) | `adapted` | Remove the Bevy resource from the core; the callback publishes one atomic | take first-wave for the platform track: it cites public SDK headers for every claim, and it is small |
| `mojave-native`: `engine/nvforever/src/graphics.rs`, `docs/spec-notes/mac-render-diagnostics.md` | A device policy for Metal: do not request timestamp queries when frame times are logged, because device allocation fails | one spec note, 52 lines | | Bevy 0.20.1 and wgpu behaviour, observed on one machine | clear | `nvengine-render`, `nvengine-settings` | `spec` | | take later: a spec to confirm on a second machine |
| `mojave-native`: `engine/nvf-play/src/audio_out/capture.rs`, `frame_pace.rs` | Silent capture of the mixer output; frame pacing | 244 + 324 lines | | | clear | `nvengine-audio`, `nvengine-platform` | `reference` | | lead only |
| `mojave-native`: whole tree | A fork of `nvforever` at an older base; its own file `SOURCE-ORIGIN.json` counts 1,390 files unchanged, 77 modified and 75 added | 1,552 files | | the changes include compiler fixes, a production and market economy of its own, and TTW notes | clear | | | | The plan counted on "macOS and Metal build fixes". The real Mac delta is small: one new file, one device policy, one launcher in Swift. The rest is gameplay of its own. Its script compiler fixes are worth checking against NVForever's current tree: the base is a month old |
| Linux | Nothing surveyed | | | | | | | | The register has no Linux source. Written here (section 4) |

### 2.17 Test methods and tooling

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `nvforever`: `parity-lab/` | A differential lab: oracle golden against candidate output, six comparators (exact, keyed, sequence, image, distribution and more), holdouts whose failures are redacted, scores per layer, history | 27 Python files, 17 scenario files | selftest with a deliberately wrong candidate | Python standard library only | clear | `nvdev-parity` (reserved) | `reimplementation` | In Rust, on the scenario schema of `nvdev-lab`; goldens stay private | take first-wave: the comparators and the holdout rule are exactly what the scoreboard's parity score needs. Written again in Rust, not ported line by line |
| `nvforever`: `tools/capture/nvse/` | Black-box probes: console-only scripts, a log verifier, a classifier of what a save keeps, a citation formatter; refuses to write into the game folder | Python | has tests | its charter says no disassembly, no source of other extenders | clear | `nvdev-harness` (reserved), `specs/observations/` | `reimplementation` | | take later: the method answers questions at rung 3 without the program |
| `nvforever`: `tools/smoke`, `tools/stress`, `tools/profile` | Scenario smoke runs, stress runs, frame-time and per-option cost profiling with a campaign file | Python | has tests | | clear | `nvdev-lab`, CI gates | `reference` | | lead only: the frame-time campaign is the model for frame-time gates |
| `nvforever`: `crates/nvf-test-data`, `fnv-sim` `actions` (action traces) | Scripted action traces as the parity scenario format | 2 files, 269 lines | 7 | | clear | `nvdata-testkit` | `reference` | | lead only |
| `openfnv`: `xtask/` (`spacing.rs`, `docs.rs`, `config_doc.rs`, `main.rs`) | Repository lints: file size, nesting, duplication, comment spacing, generated docs | 4 files, 825 lines | 12 | `syn` based | clear | `xtask` | `adapted` | Fit to the existing `lint` subcommand | take later (size S): nesting and duplication checks are new here |
| `openfnv`: `crates/openfnv-config`, `openfnv-config-derive` | Settings declared once, read from a command line, the environment and TOML with one order of priority, plus a generated reference | 11 + 8 files; 1.2k + 1.7k lines | 19 | proc macro | clear | `nvengine-settings` (reserved) | `adapted` | | take later: one schema for every setting suits `nvengine-settings` |
| `openfnv`: `tools/oracle`, `tools/parity`, `parity/ledger.tsv` | Run scenarios on the original game; a ledger of functions | Python, a 68,658-line table | | **marked** | clear, but marked | | | | do not take: section 5 |
| `byroredux`: scripts and test layout | Render test methods | `scripts/` 103 files | | | review: needs a reviewer | | `reference` | | lead only: the register wants "render test methods" |
| `cairn`: `extract/`, `conform/`, `ledger/`, `tools/corpus_audit/` | A corpus pipeline: extract plugin and archive data into a table form, compare a trace against a reference, a ledger of events, seals (manifests of the game files of several games) | 97 files; `extract` 24, `conform` 16, `tools` 21 | `extract/tests` 2 files, `conform/tests` 1 | MPL-2.0 (files taken stay MPL); the seals list the game's file names | review: needs a reviewer | `nvdev-parity`, `nvdata-cli` | `reference` | | lead only: the register says "ideas for the corpus pipeline". Never take the seal manifests: they are data about game files |
| `nvforever`: `crates/fnvtool` | The inspector with a JSON contract | 66 files, 27.1k lines | 84 | depends on every crate | clear | `nvdata-cli` (reserved) | `reference` | | lead only: a model for the contract, per PLAN 8.3 |

### 2.18 Contributor tooling setup

| Piece | Does | Size | Tests | Signals | Scan | Target | Kind | Must change | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `forge-marketplace`: `plugins/forge`, `plugins/rigor` | Two small skills: a gate between planning and building with the plan kept in a file, and a check that answers carry evidence | 7 files | none | assumes particular tools | clear | `.agents/skills/` | `reference` | | do not take: `.agents/` already has skills for claim, port, review and observation |
| `claude-session-link` | A skill and a convention for sessions on one machine to find each other | 3 files | none | writes to a file in the home folder | clear | | `reference` | | do not take: our hand-off rules are stricter (a message is never an approval) |
| `byroredux`: the hidden tool-setup folders at its root and its rules files | Working rules and setup for contributors' tools | 42 + 8,295 + 2 files in the folders | | one of the folders holds 8,295 files | review: needs a reviewer | | `reference` | | lead only: the register keeps it "as a model" |
| `nvforever`: its rules files at the root and in `parity-lab/`, and `CONTRIBUTING.md` | Written rules for contributors | | | | clear | `AGENTS.md` | `reference` | | lead only: its clean-room rules are close to ours; nothing to port |

## 3. Order of work

The first fifteen ports. Each unblocks the next. The earliest give the scoreboard its first
"clean in stopgap" rows. Kernel formats and resolution come before simulation. Every port in
this list also needs: a spec in `specs/<system>/` with tagged claims, a `parser = true` mark and a
fuzz target in `fuzz/nvdata/` for every reader of untrusted bytes, a mutation twin (a test that
fails when the feature is broken on purpose), and items in `catalogue/nvdata/` covered by a
test. A port report names the upstream commit.

| # | Piece | Target | Unblocks | Size | Must exist first |
| ---: | --- | --- | --- | --- | --- |
| 1 | `nvforever` `fnv-inflate` | new `nvdata-inflate` | Record bodies, archive contents, save bodies | S | Fuzz target for the trailer check; mutation twin; catalogue item for "stream with a wrong trailer is reported" |
| 2 | `nvforever` `fnv-esm`: `raw`, `plugin`, `edit`, `encode` | `nvdata-esm` | Typed records, the writer, the lab's plugin inspector | M | Spec `specs/esm/container.md`; fuzz target on whole files (the seeded `read_header` target only reaches the header); byte-exact rewrite test on generated plugins |
| 3 | `nvforever` `schemas/fnv` + `nvre` `schemas/{base,fnv,fo3}`, with `fnv-esm` `schema` and `decode` | `nvdata-records` | Every simulation crate; the stopgap row "Typed records" | M plus data | A register entry for the public definitions the layouts came from (question 4); specs per record family with tags; a coverage test on generated plugins; fuzz target on the schema reader |
| 4 | `nvforever` `fnv-script`: `decode`, `ir`, `unit`, `table`, `decompile`, `resolve` | `nvdata-script` | The compiler, the VM, the catalogue | M | Spec `specs/script/bytecode.md` (rung 2: the player's compiled scripts); catalogue regenerated from public documentation, not copied; fuzz target on the decoder; the depth limit as a test |
| 5 | `nvforever` `parity-lab` method | `nvdev-parity` | Parity scores for every row below; the scoreboard's third column | M | Scenario schema agreed with `nvdev-lab`; a self-test with a deliberately wrong candidate; holdout redaction test |
| 6 | `nvforever` `fnv-dds` | `nvdata-dds` | Textures for `nvengine-assets`; the inspector | S | Fuzz target; spec for the size limit; mutation twin on the BC5 decode |
| 7 | `nvforever` `fnv-script` `compile/` (gate: `nvre` corpus claim) | `nvdata-script-compile` | The console, mod script editing, round trip tests of the decoder | M | Port 4; shipped-source-to-bytecode pairs read at run time by a game-data test (T3, never committed); fuzz target on source text |
| 8 | `nvforever` `fnv-script` `vm.rs`, `vm/` core | `nvsim-script` | Quests, dialogue and every script function | L | Ports 4 and 7; host trait agreed; ids 64-bit; spec for the numeric rules; timing test kept |
| 9 | `nvforever` `fnv-save` `fos.rs`, `nvse.rs` | `nvdata-fos` | Import of old saves; the stopgap row "Original saves" | L | Ports 2 and 3; spec `specs/fos/`; fuzz target on whole saves; `RawFormId` to `FormKey` test |
| 10 | `nvforever` `fnv-ui` `xml`, `strings`, `value` | `nvdata-menu` | Menu merging in `nvmod`; the tile tree | M | Spec `specs/menu/`; fuzz target on XML; later the tree, expressions and input go to `nvsim-menu` |
| 11 | `nvforever` `fnv-vfs` statistics and contained access; `fnv-bsa` claims as tests | `nvdata-vfs`, `nvdata-bsa` | Faster loading; a check of the existing precedence | M | Observation requests for archive precedence (its notes say `[hypothesis]`); fuzz target on archive directories |
| 12 | `nvforever` `nvf-nat`, `nvf-relay`, `nvf-signal`, `nvf-signal-server` | `nvsim-net`, `nvengine-relay`, `nvengine-lobby` | Co-op transport; the two small services | M | One `Transport` trait; fuzz targets for the wire formats; a simulated-NAT test kept as is |
| 13 | `nvforever` `nvforever-codemod` WIT and `fnv-codemod` `capabilities`, `manifest`, `plan` | `nvengine-modsdk`, `nvengine-codemod` | The host, templates, `raul compat` for code mods | L | Interface file with `form-id` as 64 bits; the `add-code-mod-interface` steps; permission table as data; budget tests |
| 14 | `nvforever` `fnv-sim`: clock, inventory, leveled lists | `nvsim-time`, `nvsim-inventory` | The first simulation rows; quest and dialogue work | L | Specs per system with `[documented]` or `[observed]` tags (not the notes' `[hypothesis]`); 64-bit ids |
| 15 | `dxvk-remix-kim2091` `public/include/remix/remix_c.h` and its generated surface page | `nvengine-remix-sys` | The Windows ray tracing backend and `nvengine-render-remix` | M | Header licence recorded; bindings generated by `bindgen`; a Windows-only lane; question 6 |

After these: `nvforever` `fnv-nif` and its schemas, `fnv-world`, `fnv-nav`, `fnv-actor`,
`fnv-combat`, `fnv-phys`; `nvf-coop`; `mojave-native` `memory_budget/mac.rs`; `openfnv` `xtask`
lints; `numos` as a sky reference.

## 4. What no project gives us

Nothing clear and licensed exists for these, so they are written here from specs
(`specs/<system>/`, tags on every claim).

| System | Scoreboard row | Why nothing fits |
| --- | --- | --- |
| Quests and dialogue | `nvsim-quests`, `nvsim-dialogue` | The only working version is inside `fnv-game`, tied to one `Game` type. The marked project is not usable |
| Engine saves | `nvsim-save` | Each project's own save format is tied to its own state |
| INI files | `nvdata-ini` (exists) | No surveyed project has a reader worth taking |
| Original executable inspection | `nvdata-pe` (exists) | None of them |
| Input | `nvengine-input` | Only mixed into play layers |
| Linux platform fixes | Linux build and packaging | No Linux source in the register |
| The extenders' behaviour that needs the game's memory | Extender functions of class B and C in ADR 0050 | The three licensed extenders are tied to the game's program, and no review exists yet |
| Bink 1 video, if the game's movies use it | `nvengine-video` | The plan names a Bink 2 decoder. A reviewer must check the names in `byroredux` first, and `ffmpeg` is the fallback |
| Ogg Vorbis, DirectSound mixing | `nvengine-audio` | Only the register's plan (`libvorbis`, `wine`); not surveyed |
| Lip sync, face generation | `nvengine-audio`, `nvsim-actors` | Only the NVForever versions, tied to its `Game` |
| Fuzzing and mutation checks | Test rules here | None of the clear sources has fuzz targets or mutation checks |
| The ownership check | `nvplay-ownership` | No source has one |

## 5. Found marked material

Paths only. These files state that the project reads a public decompilation of the game's
program as a behaviour reference, or hold a table made that way. Nothing in them was taken, and
nothing is taken from the crates that lean on them. The files were found in `openfnv`, which scans
clear because the scan reads strings of the mixed sources only.

- `openfnv`: `README.md`
- `openfnv`: `LEGAL.md`
- `openfnv`: `CONTRIBUTING.md`
- `openfnv`: `GLOSSARY.md`
- `openfnv`: `SECURITY.md`
- `openfnv`: `STYLE.md`
- `openfnv`: `docs/adr/0001-record-architecture-decisions.md`
- `openfnv`: `docs/agents/README.md`
- `openfnv`: `docs/parity/README.md`
- `openfnv`: `docs/parity/ledger.md`
- `openfnv`: `docs/parity/reference.md`
- `openfnv`: `parity/ledger.tsv`
- `openfnv`: `parity/pin.toml`
- `openfnv`: `tools/parity/tests/test_ledger.py`

Several of these are statements of policy. They are listed because they say the method. The
format readers of `openfnv` cite public format documentation and are treated as clear. Its
behaviour crates are not.

In `nvforever` and `nvre` the words "decompile" and "disassembly" appear. They mean the
project's own reading of compiled scripts stored in the player's plugins, and statements that
no disassembly was used. Those are data and policy, not marked material. No path there is
listed.

## 6. Not surveyed

These were not fetched or opened. The map carries only what the register and the plan already say.
A session of the kind named can survey them.

| Source | Tier | What the register says | Status | Who may survey |
| --- | --- | --- | --- | --- |
| `nv-rs` | mixed | Original code only: launcher, platform layer, renderer plumbing, tools, packaging, CI, tests | not surveyed: needs a stopgap-side or reviewer session | A stopgap-side session that has read the fork, writing plain-language requests across the wall ([stopgap-engine.md](stopgap-engine.md)); the build side never |
| `nv-rs-fork` | mixed | The fork's own additions (CI, fuzzing, scripts, docs), plus the original code of `nv-rs` under the same rules | not surveyed: needs a stopgap-side or reviewer session | The same |
| `fnv-coop` | mixed | Its own co-op crates, simulator and checklist, after the scan | not surveyed: needs a stopgap-side or reviewer session | The same. PLAN 8.8: the crates call into the stopgap's data layout; how far the project has diverged was not measured |
| the decompilation source (id in `ports/sources.toml`) | C | Nothing. Analysis side only; never ported | not surveyed | No session on the build side. Never ported |
| `xnvse` | C | Nothing from its code; its documented interface is implemented natively | not surveyed | Rebuilds come from public documentation ([specs/rebuilds/xnvse.md](../specs/rebuilds/xnvse.md)) |
| `psycho` | C | Nothing from its code | not surveyed | None; a shared fault is fixed from observation |
| `showoff-nvse` | C | Nothing from its code; documented functions rebuilt | not surveyed | None |
| `knvse` | C | Nothing from its code; its documented animation interface is a reference | not surveyed | None |
| `fo4-remix` | C | Nothing | not surveyed | None |
| `depth-resolve` | B | The depth resolve graphics plugin, piece by piece, from published source | not in this task | A porter, with the reviewer's note on every piece |
| `libvorbis` | B | The Ogg Vorbis decoder the game links, from the version it uses | not in this task | A porter |
| `stewie-tweaks-inis` | B | Setting names and values; never its comments | not in this task | A porter, for a spec |
| `wine` | B | D3DX texture functions and DirectSound mixing; single functions with notice | not cloned: planned only | A porter, per function |
| `ffmpeg` | B | The Bink video and audio decoders, as a second source | not cloned: planned only | A porter, per file header |

## 7. Open questions for the owner

1. **Tier B sources have nothing but file names here.** The scan marks every file of a tier B source `review`, so `byroredux`, `fnv-rewritten`, `new-vegas-rtx`, `remix-wrappers`, `reroaded` and `cairn` were seen by name and size only. Options: (a) a reviewer session reads READMEs and design documents only and records a note per source; (b) change the scan so that documentation files of tier B sources scan clear; (c) leave them until a piece is chosen. Recommendation: (a), starting with `byroredux` (the movie decoders and the render test methods) and `fnv-rewritten` (streaming budgets and jobs).
2. **Extender repositories carry a copy of another extender's source.** By file names, `jip-ln-nvse` (`nvse/`), `anh-nvse` (`nvse/`, `common/`) and `johnnyguitar-nvse` (`nvse/`, `shared/`) hold vendored trees. The register records `xnvse` as tier C, with no licence. Options: (a) add `excluded_paths` for those folders now; (b) rely on the reviewer to spot them. Recommendation: (a), so the scan says `excluded` and nobody opens them by accident.
3. **The licence of `numos` is wider than the register says.** Its notices show Apache-2.0 with MIT parts from the Remix runtime and community forks, and two night-sky data files under CC BY-SA 3.0 IGO. Options: (a) record `Apache-2.0 AND MIT`, take no `.bin` data, rebuild it from the public catalogues; (b) record the data licence as a separate data class and take the files with attribution; (c) use `numos` as a reference only. Recommendation: (a), and (c) until `nvengine-render` draws a sky.
4. **The record layouts come from xEdit, which is not a source entry.** The schema files of `nvforever` and `nvre` were re-expressed from xEdit's public definitions (MPL-2.0). `lodwright-gen` already holds one xEdit port with a marker exemption. Options: (a) add an `xedit` source entry and a ledger entry for the schema data, keeping the notice; (b) treat layouts as facts and record only a spec. Recommendation: (a).
5. **Which script compiler is the base.** `nvre` has the strongest claim (5,681 of 5,681 compilable units byte-exact, a hand-kept opcode table). `nvforever` has the one that shares its tree, table and VM, and lowers the extender's second language. Options: (a) base on `nvforever`, gate on the `nvre` claim; (b) base on `nvre` and add the second language later; (c) keep both until the gate runs. Recommendation: (a).
6. **Which Remix header the bindings follow.** The plan says the runtime is the fork's `fnv/dev` branch. Its C API has 124 function types against 79 in the stock header, and an ABI line of its own that the runtime enforces. Options: (a) bind to the fork's header only, record MIT for it in the register; (b) bind to both with a feature; (c) wait for the fork's changes to reach stock. Recommendation: (a).
7. **Who surveys the mixed sources.** `nv-rs`, `nv-rs-fork` and `fnv-coop` need a session that may read them, and its notes cross the wall as plain language. Options: (a) a stopgap-side session produces a map of original-only pieces; (b) wait until the scoreboard has three rows in "clean in stopgap". Recommendation: (a), after ports 1 to 4.
8. **The parity lab language.** The lab of `nvforever` is Python with the standard library only. Options: (a) write `nvdev-parity` in Rust from its method (comparators, holdouts, scores); (b) keep a Python lab under `tools/`; (c) call the original lab as an external tool. Recommendation: (a), because every other check here is Rust and `nvdev-lab` already holds the request and result types.
