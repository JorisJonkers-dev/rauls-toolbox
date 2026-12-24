# loot

Load-order sorting for Fallout: New Vegas and Tale of Two Wastelands, copied with its feature catalogue and its fuzz
workspace from the `loot-rs` repository (ledger `ports/ledger/loot-rs/`). What a player does with it in Raul is on the page
[load order sorting](../features/load-order-sorting.md).

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`loot-core`](../../crates/loot-core/) | domain | The rules: masterlist, conditions, sort, check. Its readers of formats moved to `nvdata-esm`, `nvdata-bsa` and `nvdata-pe` (the plugin header is `nvdata_esm::read_header`, which `loot-core` reads in the form loot uses; modules `loot_records`, `sorter_index`; the executable version is `nvdata_pe::version_block`). |
| [`loot-api`](../../crates/loot-api/) | service | Sort or check a load order for a mod manager; reads the files (its edge files open them and hand the reader to the data crates). |
| [`loot-cli`](../../crates/loot-cli/) | app | The program `loot-rs`. |
| [`loot-testkit`](../../crates/loot-testkit/) | testkit | Fixtures, a model world and the catalogue ids for tests. |

There is no `loot-contract` crate; see the README of `loot-api` for why.

Not crates:

- [`catalogue/loot/`](../../catalogue/loot/): The feature catalogue that tally reads.
- [`fuzz/loot/`](../../fuzz/loot/): The fuzz workspace for the component's parsers (its own package, outside the workspaces).

## Documents of `loot-rs`

Brought from the `loot-rs` repository with their text ([`docs/components/loot/`](loot/)); links and paths that named the old layout were changed. [README](loot/README.md), [overview](loot/OVERVIEW.md), [usage](loot/USAGE.md), [library interface](loot/API.md), [compatibility with LOOT](loot/COMPATIBILITY.md), [groups](loot/GROUPS.md), [resource limits](loot/RESOURCE-LIMITS.md), [tests](loot/TESTING.md), [upstreams and licences](loot/UPSTREAMS.md), [differential testing](loot/ORACLE.md), [text captured from the LOOT application](loot/LOOT-APP-CAPTURE.md), the [runbook of the private oracle runner](loot/runbooks/private-oracle-runner.md), the [old decision list](loot/decisions/DECISIONS-before-monorepo.md) and the [changelog before the monorepo](loot/CHANGELOG-before-monorepo.md). The licence notice is [`notices/loot-rs/NOTICE.md`](../../notices/loot-rs/NOTICE.md).

## Scripts

Brought from `loot-rs` into [`scripts/loot/`](../../scripts/loot/), with paths for the flat crates folder and a `Ported-From` mark on each (ledger `ports/ledger/loot-rs/loot-scripts.toml`). None needs game data, and none runs in CI.

| Script | Does |
| --- | --- |
| `oracle/run.py`, `oracle/compare.py`, `oracle/loot_driver.py`, `oracle/materialise.py` | Run `loot-rs` and libloot on the synthetic cases of `crates/loot-cli/tests/` and compare the sorted orders ([ORACLE](loot/ORACLE.md)). Each has `--selftest`. |
| `oracle/random_diff.py`, `oracle/libloot-driver/` | The differential test on random synthetic load orders; the Rust driver is its own workspace and needs libloot from crates.io |
| `oracle/esplugin-diff/` | The header and record readers of `nvdata-esm` (`read_header` with the sorter's rules, `loot_records`) against esplugin; its own workspace, with its own tests (`cargo test --manifest-path scripts/loot/oracle/esplugin-diff/Cargo.toml`) |
| `oracle/oracle_run.py`, `oracle/oracle_ci_report.py`, `oracle/oracle-ci/real-data.yml` | The owner's real-data comparison and the workflow template of the private runner ([runbook](loot/runbooks/private-oracle-runner.md)) |
| `loot-app-capture/capture.sh` | Captures the text of the LOOT application for a synthetic case, under Wine ([LOOT-APP-CAPTURE](loot/LOOT-APP-CAPTURE.md)) |
| `fuzz-run.sh` | Runs the fuzz targets of `fuzz/loot/` for a fixed time each, with the committed seeds and the masterlists of the golden cases |

## No masterlist data in the repository

The community masterlist of LOOT is CC0 data that changes weekly. It is never copied here: tests write their own small YAML and generate plugin bytes with `loot-testkit`; the one test that reads the real masterlist is ignored and takes the file from `LOOT_RS_MASTERLIST` (see [TESTING](loot/TESTING.md)). loot-rs stated the rule in its `CLAUDE.md` and had no check for it. `cargo xtask guard` now refuses a tracked YAML file over 32 KiB in `crates/loot-*`, `catalogue/loot`, `scripts/loot` or `fuzz/loot` unless its first line is `# synthetic` (a generated file says how it was made after that). The largest YAML file there is 6 KiB. The check cannot tell a small copy of a masterlist from a small made-up one; review holds that.

## Tests

```
cargo nextest run --locked -p loot-core -p loot-api -p loot-cli
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
