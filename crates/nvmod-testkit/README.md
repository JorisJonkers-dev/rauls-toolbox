# nvmod-testkit

Builds synthetic MO2 instances, base game stand-ins and mod archives in code, so no real game or mod file is ever needed.

Role: testkit. MO2 instances, base game stand-ins, archives of mods, links, scripts that stand in for programs, generated in code; a `[dev-dependencies]` entry of the shipped crates. The generators that are not about mod management (PE, BSA, plugin, save, temporary folders, case probe) are in `nvdata-testkit`; this crate re-exports none of them. Its `covers` and `ids` are generated from `catalogue/nvmod/`.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-testkit.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).

A whole fake install or a set that joins several families is built by [`nvdev-synth`](../nvdev-synth/README.md) on top of these helpers; see "Synthetic worlds" in `docs/testing.md`.
