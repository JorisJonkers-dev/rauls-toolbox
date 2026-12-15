# nvmod-saves

Saves are never damaged: list, back up, restore, transfer and check the saves of a profile, and guard them across a run.

Role: service. Saves are never damaged: list, back up, restore, transfer and guard. Five files do input and output.

Edge files: `src/backup.rs`, `src/guard.rs`, `src/lib.rs`, `src/list.rs`, `src/transfer.rs`.

## To tighten

- The checks (`check.rs`) are pure; the guard and transfer decisions would be separated from the reads and writes.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-saves.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
