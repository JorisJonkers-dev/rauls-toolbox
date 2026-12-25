# raul-drivers

The drivers of the components that Raul runs: Tale of Two Wastelands through `ttwright` and the distant view through `lodwright` (both linked in process), the add-ons, and the LOD settings. It also holds `contracts/`: the schema of the journal of a setup with its fixtures, and the schema of the request to the LOD generator; the tests of `raul-core` read them.

Role: `seeded`: the in-process TTW install links `ttwright-media`, an adapter, which a service may not; sorting it is a Task of its own. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-drivers.toml`). See [docs/components/raul.md](../../docs/components/raul.md).
