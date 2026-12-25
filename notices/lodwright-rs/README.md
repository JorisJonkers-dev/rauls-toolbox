# lodwright-notices

Plain files, not a crate. They are the notices and the clean-room provenance records of the
`lodwright-*` tools, kept as the `lodwright-rs` repository wrote them. Do not edit the records.

`SOURCE.txt` carries the ledger mark (`lodwright-rs/lodwright-notices`), so the records need none.

| Path | Holds |
| --- | --- |
| `provenance/sources.toml`, `provenance/rows/` | One row per fact the code takes from a public source, with its licence |
| `provenance/LOG.md` | The frozen log of the first rows |
| `provenance/fixture-allowlist.txt` | Committed files the source's data guard let through (none) |
| `LICENSES/MPL-2.0.txt` | The MPL-2.0 text for `lodwright-core`, `lodwright-gen` and `lodwright-api` |
| `THIRD-PARTY-NOTICES.md` | The notices of the crates the tools depend on |
| `unused-rows.tsv` | The dated, counted list of rows that no `// source:` comment cites. Not a record of the source repository: it belongs to the lint rule below |

The reader of the ground of a cell came from `lodwright-core` and now lives in `nvdata-land` (ledger
`ports/ledger/lodwright-rs/lodwright-land.toml`). The rows about it stay here, and its comments cite them.

The source files refer to the rows with `// source: <id>` comments. The source repository checked
those references with its own `xtask guards provenance`. That check is carried as `xtask/src/provenance_rows.rs`
and runs in `cargo xtask lint` (ledger `ports/ledger/lodwright-rs/lodwright-provenance-check.toml`): every comment names a row,
the rows are well formed, and every row is cited, apart from the rows listed in `unused-rows.tsv`.
