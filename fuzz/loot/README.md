# Fuzz targets

Own workspace (`cargo-fuzz`, nightly toolchain). See [docs/TESTING.md](../docs/TESTING.md#fuzzing) for what each target
asserts.

| Target | Parser or property |
| --- | --- |
| `masterlist_yaml` | `metadata::parse`, the alias counter, and the conditions it yields |
| `condition` | `condition::eval_str`, and the print and parse round trip |
| `plugin_header` | `loot_core::plugin_header::header_data_size`, `parse_header` (the sorter's rules over `nvdata_esm::read_header_with`) |
| `plugin_roundtrip` | `nvdata_esm::synthetic::synthetic_plugin` then `plugin_header::parse_header` |
| `plugins_txt` | `env::parse_plugins_txt` |
| `exe_version` | `loot_api::exe_version::preflight` and `evaluate` (feature `executable-versions`) |
| `plugin_records` | `nvdata_esm::loot_records::read_records_from` |
| `archive_tables` | `nvdata_bsa::sorter_index::read_archive_from` |
| `sort_graph` | `sort::sort`: a generated set of plugins, groups, rules and overlaps |

```sh
scripts/fuzz-run.sh                    # every target, 15 seconds each, seeded
scripts/fuzz-run.sh condition 600      # one target, ten minutes
```

`seeds/<target>/` holds small hand-made inputs (conditions, synthetic plugin headers, and for each of the other targets
an empty file, one byte and a short malformed header). The pull request pipeline compiles every target
(`cargo xtask fuzz check`) and replays every seed through its target (`cargo xtask fuzz replay`); the nightly workflow
fuzzes each for a minute. A crash is uploaded as an artifact; turn its
input into a unit test next to the parser before fixing it.
