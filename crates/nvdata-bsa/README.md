# nvdata-bsa

Bounded, read-only reader of the directory of a BSA archive (version 104, Fallout 3 and New Vegas): names and sizes, never contents.

Role: service. It reads the directory of an archive from bytes, a reader or a path; only `src/file.rs`, the read of a path, does input and output.

Edge files: `src/file.rs`, `src/lod_extract.rs`, and the three files of `src/installer_archive/` (builder, streaming builder, sizes).

## To tighten

- The crate would become a domain crate. `read_file` would move to its callers (`nvmod-conflicts`, `nvmod-deploy`) or to a store adapter, which leaves `read_bytes` and `read_directory`.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-bsa.toml`). Moved to the data family from `nvmod-*`. See [docs/components/nvdata.md](../../docs/components/nvdata.md).

## One parse, three views

The directory of an archive is parsed in one place, `lod_reader::read_index` (crate private). `read_directory` and `read_bytes` (this file's `Directory`), `lod_reader::Archive` and `sorter_index::read_archive_from` are views of it: they validate the same way, refuse the same archives and list the same files, and each only makes its own form of the names and says the error in its own words. `sorter_index` also takes versions 103 and 105 and refuses tables over 64 MiB; those are options of the parse.

**A damaged archive is refused whole, with an error; it is never listed in part.** Damaged means: a table runs past the end of the file or past the limit; the folder record offset is not 36; the folder counts do not add up to the file count; a folder record does not point at its block (blocks follow each other in record order, the names follow the last block); a file has no name; the data of a file lies outside the file; the archive is big-endian, `XMem` (version 104) or stores no names while it holds files. The directory does not read data, so a stated size that stays inside the file is found only on extraction. The header's total length of folder names is used by no reader: shipped archives get it wrong. The full statement is in the crate docs (`src/lib.rs`).

Tests: `src/lod_reader_damage_tests.rs` (every damage the testkit can generate, against every view), `tests/readers_overlap.rs` (the views agree on generated and damaged archives; the case count of its property tests is 512, or `PROPTEST_CASES`), the fuzz target `bsa_directory` of `fuzz/nvmod` (all views, with seeds for each damage).

## Modules that came from other tools

Readers of BSA files that lived in tool components moved here. The three readers of the directory are merged as above (`docs/components/nvdata.md`, section "Readers that overlap", says what is left: nothing; the size query of the installer reads through `lod_reader::Archive` too).

| Module | From | Does |
| --- | --- | --- |
| `lod_reader` | `lodwright-assets` `bsa` | The one parse of the directory, and the BSA v104 reader of lodwright on it: entries with their names in any case and separator, compressed or not, with the size of an entry capped by the caller. Its error is `lod_error::Error`; `lod_path::normalise` is the name folding. |
| `lod_writer` | `lodwright-assets` `pack` | The BSA v104 writer: the game's name hashes, records in hash order, at any thread count the same bytes; in memory or streamed. |
| `lod_extract` | `lodwright-assets` `extract` | Extracts an archive into a temporary folder that is removed when dropped. An edge file. |
| `installer_archive` | `ttwright-api` `services/archive/bsa` | The archive builders of the TTW installer on the `ba2` crate (`BsaBuilder`, `StreamingBsaBuilder`), the way to open an archive and to unpack its files with that crate (`open_file`, `open_bytes`, `unpack`: they check the table and the sizes first, and refuse a damaged archive), and the query of the sizes of files in an archive (`get_bsa_file_sizes`, on the shared reader). Edge files: the four files of the module. Its error type is `anyhow::Error`, as it was; the module carries the lint allows that `ttwright-api` carried for this code. |
| `sorter_index` | `loot-core` `archives` (GPL-3.0-or-later) | The archives a plugin loads and the files (as 64-bit path keys) they list, for the overlap between plugins; takes its limits from a shared budget (`nvbase-jobs::budget`). File opening stays in `loot-api` (`src/archives.rs`). |

The `license` field of the crate is the expression for everything it holds: `GPL-3.0-only AND GPL-3.0-or-later`.
