# nvmod-tools

The tools and data files with a pinned version: the lock file, the fetch, the checks and the store. It also counts the commands of script extenders that plugins call.

Role: service. The lock file, acquisition, verification and trust, and the schema of what nv-rs says it can do. `acquire.rs`, `capabilities.rs`, `store.rs` and `trust.rs` do input and output.

Edge files: `src/acquire.rs`, `src/capabilities.rs`, `src/store.rs`, `src/trust.rs`.

## To tighten

- The count of extender commands (`usage.rs`) and the reader of `capabilities.json` are about nv-rs and plugins, not about tools; they would move out.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-tools.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
