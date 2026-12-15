# nvmod-plan

Runs the game and tools through an Instance's staged view: the executables registry, the Instance lock and the launch plan.

Role: service. The executables registry, the Instance lock and the launch plan. `lock.rs`, `native.rs` and `plan.rs` do input and output.

Edge files: `src/lock.rs`, `src/native.rs`, `src/plan.rs`.

## To tighten

- Starting a program moves to the `raul-engine-*` adapters, which leaves the profile-to-launch-plan code pure.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-run.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
