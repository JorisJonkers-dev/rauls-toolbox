# nvmod-journal

The rollback journal of an nvmod Instance: entries, backups, undo and rollback.

Role: service. The rollback journal is files, so both files are edge files.

Edge files: `src/lib.rs`, `src/retention.rs`.

## To tighten

- The entries and the decision of what to undo would move into a pure file, leaving the reads and writes in the edge.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-journal.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
