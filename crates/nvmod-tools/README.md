# nvmod-tools

Runs the external tools nvmod drives: versioned contracts, schema validation of their output and the one subprocess runner.

Role: service. The external tools nvmod drives: versioned contracts, schema validation of their output, acquisition and trust. `acquire.rs`, `capabilities.rs`, `store.rs` and `trust.rs` do input and output.

Edge files: `src/acquire.rs`, `src/capabilities.rs`, `src/store.rs`, `src/trust.rs`.

## To tighten

- Mostly removed by the plan: tools are called in process through their `-api` crates; what is left (contract validation) goes to `raul-jobs`.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-tools.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
