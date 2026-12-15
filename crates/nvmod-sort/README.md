# nvmod-sort

The Load order of a Profile: sorted by loot-rs, written to plugins.txt and loadorder.txt, and encoded in plugin file modification times.

Role: service. It sorts the load order with `loot-rs` and writes plugins.txt and loadorder.txt: the whole crate is one edge file.

Edge files: `src/lib.rs`.

## To tighten

- The list model goes to `nvdata-loadorder`; the sorting stays here and calls `loot-api`. The decisions (proposal, slots) would be separated from the reads and writes.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-loadorder.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
