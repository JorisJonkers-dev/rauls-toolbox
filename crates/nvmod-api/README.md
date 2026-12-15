# nvmod-api

The library API of nvmod: typed requests and results for mods, the Load order, saves and the run plan, with progress, cancel and copyable errors, called in process.

Role: service. It runs one job from request to outcome over the job crates, with progress and cancel. Four files do input and output (`doctor.rs`, `job.rs`, `profile_ops.rs`, `verify.rs`).

Edge files: `src/doctor.rs`, `src/job.rs`, `src/profile_ops.rs`, `src/verify.rs`.

## To tighten

- The request and result types (and their schemars schemas) are documents that cross a process; they would move to `nvmod-contract`.
- The reads of `doctor.rs`, `job.rs`, `profile_ops.rs` and `verify.rs` would move into the job crates or behind a seam.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-api.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
