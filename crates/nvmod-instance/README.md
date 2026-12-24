# nvmod-instance

The nvmod Instance: storefront detection of a base copy and the Instance skeleton on disk.

Role: service. The Instance on disk: its folder skeleton, the storefront of a base copy, the hard link with a safe copy fallback (`links`), the step point of a cancel and its test hooks (`cancel`; the stop flag itself is `nvbase_jobs::cancel`), the player's catalogue overlay folder (`catalog_overlay`), and the picks of a Profile with the asset rules of the Instance (`picks`; what they mean is in `nvmod-assets`). Seven files do input and output.

Edge files: `src/cancel.rs`, `src/catalog_overlay.rs`, `src/instance.rs`, `src/links.rs`, `src/masters.rs`, `src/picks.rs`, `src/storefront.rs`.

## To tighten

- `storefront.rs` moves to `nvplay-install`; `links.rs` and the step point in `cancel.rs` are file and process work that every tree builder shares and would move to a `nvbase` crate.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-instance.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
