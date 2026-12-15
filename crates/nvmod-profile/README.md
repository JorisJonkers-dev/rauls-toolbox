# nvmod-profile

Profile materialisation: the per-profile game INIs, the INI tweak merge, local saves, the plugin lists and archive invalidation, placed in a Wine prefix before a launch and collected after it.

Role: service. Profile materialisation: INIs, tweak merge, local saves, plugin lists and archive invalidation. Five files do input and output.

Edge files: `src/lib.rs`, `src/settings.rs`, `src/target.rs`, `src/tweaks.rs`, `src/txn.rs`.

## To tighten

- Placing files in a Wine prefix is dropped (plan decisions 57, 58); `nvmod-plugins` would merge in. The tweak merge and the archive-invalidation rules are pure and would be separated from the writes.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-profile.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
