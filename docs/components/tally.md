# tally

The feature catalogue and progress tool of the Raul projects: each product keeps a catalogue of the features it must have, its tests carry typed tags that name the features they prove, and tally draws the progress reports. Seeded from the `tally` repository at commit `9f71ce55987e060429a0253a5ac81cb70bde615f` (ledger `ports/ledger/tally/`); the licence and the source record are in `notices/tally/`.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`tally`](../../crates/tally/) | support | The library behind `cargo xtask tally` (tally is no program of its own): `check`, `report`, `ingest`, `refs`, `ids` and `doc`. Its README and `docs/` (format, usage, decision 0001) came with it; the one image of the README is left out because the guard refuses images. |

## Not crates

- [`catalogue/tally/`](../../catalogue/tally/): tally's own catalogue, tagged by its own tests. Its paths are relative to the crate, so it runs as `cargo xtask tally check --root crates/tally --catalogue ../../catalogue/tally`.
- [`notices/tally/`](../../notices/tally/): the licence text and the source record.

## Use

The catalogues of the other products are in `catalogue/<product>/`; their paths are relative to the repository root and each lists the flat folders of its product's crates. `cargo xtask catalogue check` runs `tally check` on all of them (the `Catalogue ids` job in `pr.yml` runs it with `--base`); see [docs/testing.md](../testing.md). `pages.yml` ingests the nightly JUnit files and renders one report per catalogue.

A build script that wants typed ids includes the one shared generator copy `catalogue/tally_ids_gen.rs` (written by `cargo xtask tally ids --generator`), as every testkit does. The library also exports the generator (`tally::ids`, standard library only) for a build script that prefers to call it.

## Documents of `tally`

The format, usage and decision documents came with the crate (see [Crates](#crates)). The [changelog before the monorepo](tally/CHANGELOG-before-monorepo.md) is the one document added later.

## Tests

```
cargo nextest run --locked -p tally
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md).
