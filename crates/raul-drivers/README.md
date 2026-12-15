# raul-drivers

The drivers of the components that Raul runs: Tale of Two Wastelands through `ttwright` and the distant view through `lodwright` (both linked in process), the add-ons, the LOD settings, and the `raul-events` stream. It also holds `contracts/`: the JSON schemas of Raul's documents, their fixtures and the pinned snapshots of the schemas of the components, which the tests of `raul-core` and `raul-cli-legacy` read.

Role: `seeded`: the in-process TTW install links `ttwright-media`, an adapter, which a service may not; sorting it is a Task of its own. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-drivers.toml`). See [docs/components/raul.md](../../docs/components/raul.md).
