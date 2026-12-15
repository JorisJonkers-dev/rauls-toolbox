# nvmod-backup

Snapshots of a profile's lists and INIs: create, list, restore and prune, with a manifest of hashes.

Role: service. Every file reads or writes (the crate is snapshot files), so every file is an edge file.

Edge files: `src/clock.rs`, `src/files.rs`, `src/lib.rs`, `src/pins.rs`, `src/restore.rs`, `src/retention.rs`.

## To tighten

- The decisions (which files a snapshot holds, retention, pins) would move into pure files, leaving only the reads and writes in the edge files; `clock.rs` would become a value passed in.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-backup.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
