# lodwright

LOD generation for Fallout: New Vegas and Tale of Two Wastelands: six crates and their companion folders, from the `lodwright-rs` repository (ledger `ports/ledger/lodwright-rs/`). `notices/lodwright-rs/` holds the notice and provenance files that its clean-room rules require, kept as written. What a player does with it in Raul is on the page [LOD generation](../features/lod-generation.md).

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`lodwright-core`](../../crates/lodwright-core/) | domain | The clean-room core: the land, cells and placed objects read from plugins, heightfield and raster math, terrain meshes, the choice of far objects and trees, and the names of the output files. |
| [`lodwright-contract`](../../crates/lodwright-contract/) | contract | The documents lodwright prints for its callers (plan v1, result v1, events), their JSON Schemas and digests. |
| [`lodwright-api`](../../crates/lodwright-api/) | service | Library API of lodwright: LOD generation called in process, with progress, cancel and copyable errors. |
| [`lodwright-cli`](../../crates/lodwright-cli/) | app | The program `lodwright`. |
| [`lodwright-testkit`](../../crates/lodwright-testkit/) | testkit | Synthetic fixture builders for the `lodwright-*` tools: plugin bytes, LAND heights, DDS headers and shape sets, all made in code. |
| [`lodwright-gen`](../../crates/lodwright-gen/) | service | Library entry point of lodwright: generates the LOD files of a worldspace into an output folder. |

The readers and writers of archives, meshes, textures and plugin headers live in the data family. The crates `lodwright-assets`, `lodwright-plugin-meta`, `lodwright-nif` and `lodwright-dds` of the old repository are gone:

| Was | Now |
| --- | --- |
| `lodwright-assets` `bsa`, `error`, `path` | `nvdata-bsa`: `lod_reader`, `lod_error`, `lod_path` |
| `lodwright-assets` `pack` | `nvdata-bsa`: `lod_writer` |
| `lodwright-assets` `extract` | `nvdata-bsa`: `lod_extract` (an edge file) |
| `lodwright-assets` `resolve` | `nvdata-vfs`: `lod_resolve` |
| `lodwright-assets` `stub` | `nvdata-esm`: `lod_stub` |
| `lodwright-plugin-meta` | `nvdata-esm`: `read_header_with` (rules `LODWRIGHT`) and `check_master_order` |
| `lodwright-nif`, `lodwright-dds` | `nvdata-nif`, `nvdata-dds` |

Not crates:

- [`catalogue/lodwright/`](../../catalogue/lodwright/): The feature catalogue that tally reads.
- [`schemas/`](../../crates/lodwright-contract/schemas/): The JSON schemas of the contracts, inside `lodwright-contract`.
- [`fuzz/lodwright/`](../../fuzz/lodwright/): The fuzz workspace for the component's parsers (its own package, outside the workspaces).
- [`notices/lodwright-rs/`](../../notices/lodwright-rs/): Licence notices and provenance records. Plain files, no crate.

## Documents of `lodwright-rs`

Brought from the `lodwright-rs` repository with their text ([`docs/components/lodwright/`](lodwright/)); links and paths that named the old layout were changed. [README](lodwright/README.md), [overview](lodwright/OVERVIEW.md), [usage](lodwright/USAGE.md), [design](lodwright/design.md), [contracts](lodwright/contracts.md) and one page per [request option](lodwright/contracts/options/README.md), the [format specifications](lodwright/spec/README.md), [decisions](lodwright/decisions/), [regressions](lodwright/regressions/), the [gap list](lodwright/gap-list.md), the [release test](lodwright/RELEASE-TEST.md), the [owner runbook](lodwright/owner-runbook.md), [tests](lodwright/TESTING.md) and the [changelog before the monorepo](lodwright/CHANGELOG-before-monorepo.md). The catalogue evidence of lodwright points at these pages.

## Tests

```
cargo nextest run --locked -p lodwright-core -p lodwright-contract -p lodwright-api -p lodwright-cli -p lodwright-testkit -p lodwright-gen
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
