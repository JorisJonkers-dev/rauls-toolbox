# nvmod-doctor

The read-only NVSE doctor: composes PE inspection, the catalogue and the MO2 import into one report.

Role: service. It composes PE inspection, the catalogue and the MO2 readers into one report; `engine_signs.rs`, `game.rs`, `order.rs`, `other_game.rs`, `readiness.rs` and `ttw_ini.rs` read files.

Edge files: `src/engine_signs.rs`, `src/game.rs`, `src/order.rs`, `src/other_game.rs`, `src/readiness.rs`, `src/ttw_ini.rs`.

## To tighten

- The checks in the edge files would take the values they read as arguments, so that they can be tested without a disk.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-doctor.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
