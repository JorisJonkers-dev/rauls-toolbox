# loot-api

The library a mod manager calls, role `service`: sort or check a load order against a masterlist (`api`), with the
messages, Bash Tags and cleaning data that apply, the file-system load order the conditions are evaluated against
(`env::FsEnv`), and the readers that open files for the data crates (`plugin`, `records`, `archives`, `exe_version`).
The rules are in `loot-core`; `raul sort` is the command.

Features: `executable-versions` (default) reads `version()` and `product_version()` of executables through
`loot-condition-interpreter`; `serde` adds `Serialize` for `SortOutput` and its parts, for the comparison with
libloot (`examples/sort_json.rs`).

## Edge files

`src/env.rs` (`FsEnv`: lists directories, finds files, reads plugins and checksums), `src/load.rs` (reads plugins and
archives for a sort, with a cache keyed on file stamps), `src/files.rs` (the masterlist and its `.metadata.toml`, a
text file under `Data`, `$HOME`), `src/plugin.rs`, `src/records.rs`, `src/archives.rs` and `src/exe_version.rs` (each
opens files and hands the reader to its module in the data crates: `loot_core::plugin_header` (over `nvdata_esm::read_header`),
`nvdata_esm::loot_records`, `nvdata_bsa::sorter_index`, `nvdata_pe::version_block`). `src/api.rs` and the rest have no
input or output.

## To tighten

Most files of this crate are edge files. The reads would move behind a seam (a `Files` trait owned by this crate,
implemented by an adapter) if a second way of reading a game directory ever exists, for example the virtual file
system of `nvdata`.

## Contract crate

The types of the sort result (`SortOutput` and its parts) and their `Serialize` impls stay here, with no
`loot-contract` crate: the types are `#[non_exhaustive]` and `api.rs` builds them with struct expressions, which
another crate may not, and the impls must sit with the types. Moving them would mean rewriting how the sort builds
its result.

## Tests

Unit tests next to the code, the checks and validation tests that run over real files (`src/check_tests.rs`,
`src/validate_tests.rs`), and the API tests in `tests/`, which use `loot-testkit`.
