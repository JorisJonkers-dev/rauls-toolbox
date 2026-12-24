# ttwright

Builds Tale of Two Wastelands: a rewrite of SulfurNitride/TTW_Linux_Installer, seeded from the `ttwright-rs` repository (ledger `ports/ledger/ttwright-rs/`); see `crates/ttwright-core/ORIGIN.md` (the notices of every ttwright crate stay in `ttwright-core`). The Raul command is `raul ttw ...`.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`ttwright-core`](../../crates/ttwright-core/) | domain | The models of an install: manifest, assets, locations, checks, the install configuration and the safe path join. |
| [`ttwright-contract`](../../crates/ttwright-contract/) | contract | The documents ttwright prints for its callers: the result and event Contracts, error codes, the handshake and their JSON Schemas. |
| [`ttwright-api`](../../crates/ttwright-api/) | service | The TTW and MPI install service: install runner, preflight, journal and resume, archives, checks, game detection. Owns the `AssetMedia` seam. The archive builders and the size query live in `nvdata-bsa` (`installer_archive`) and are re-exported here. |
| [`ttwright-media`](../../crates/ttwright-media/) | adapter | Audio, asset operations, patching, archive staging and logs; implements the seam. The `unsafe` code of the audio code lives here. |
| [`ttwright-store`](../../crates/ttwright-store/) | adapter | The SQLite cache of extracted archive files. No program uses it any more. |
| [`ttwright-cli`](../../crates/ttwright-cli/) | app | The ttwright command: install, inspect and verify MPI packages, with JSON result and event Contracts. It wires the media adapter to the service. |
| [`ttwright-testkit`](../../crates/ttwright-testkit/) | testkit | Synthetic fixtures for the tests of ttwright: MPI packages, manifests, game copies and archives, all generated in code. |

Not crates:

- [`catalogue/ttwright/`](../../catalogue/ttwright/): The feature catalogue that tally reads.
- [`schemas/`](../../crates/ttwright-contract/schemas/): The JSON schemas of the contracts, inside `ttwright-contract`.
- [`fuzz/ttwright/`](../../fuzz/ttwright/): The fuzz workspace for the component's parsers (its own package, outside the workspaces).

## Documents of `ttwright-rs`

Brought from the `ttwright-rs` repository with their text ([`docs/components/ttwright/`](ttwright/)): [README](ttwright/README.md), [overview](ttwright/OVERVIEW.md), [usage](ttwright/USAGE.md), the [decision to publish on crates.io](ttwright/decisions/0001-publish-on-crates-io.md) and the [changelog before the monorepo](ttwright/CHANGELOG-before-monorepo.md). The description of the origin (`FORK.md`) is [`crates/ttwright-core/ORIGIN.md`](../../crates/ttwright-core/ORIGIN.md).

## Tests

```
cargo nextest run --locked -p ttwright-core -p ttwright-contract -p ttwright-api -p ttwright-media -p ttwright-store -p ttwright-cli -p ttwright-testkit
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
