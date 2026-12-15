# loot-core

The rules of loot, role `domain`: the masterlist reader (`metadata`), the condition language (`condition`), the
sort (`sort`, `overlap`, `explain`), the check of a load order (`check`, `validate`). Nothing here opens a file, starts a process or reads the
environment or the clock. The readers that used to be here, of the plugin header and records, of the BSA archives of a
plugin and of the version of an executable, are modules of the data crates: `nvdata_esm::read_header` (its header, in the form loot uses: `plugin_header`),
`nvdata_esm::loot_records`, `nvdata_bsa::sorter_index` and `nvdata_pe::version_block`.

## Seams

- `condition::Env` is what a condition is evaluated against (files, active plugins, versions).
- `env::LoadOrderEnv` extends it with what `check` and `validate` ask of the load order: the slots, where a plugin
  is, whether it is installed or active, and the text of a file under `Data` (the `BashTags` files).

`loot-api` implements both over the files on disk (`FsEnv`) and opens the files that those readers read.

## Notices

`nvdata-esm`'s `src/header.rs`, `src/synthetic.rs` and `src/header_tests.rs` (once `src/plugin.rs` here) are MIT and kept as separate files; see `NOTICE.md`. Files that came from libloot keep their
`GPL-3.0-or-later` line.

## Tests

Unit tests next to the modules, and the property and limit tests in `tests/`. They use `loot-testkit`.
