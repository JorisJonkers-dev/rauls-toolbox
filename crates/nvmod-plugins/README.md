# nvmod-plugins

Reads and edits the plugin list of an nvmod profile: enable, disable, move, lock.

Role: service. It reads and edits the plugin list of a profile through `nvmod-sort` and `nvmod-journal`; it has no file access of its own, so no edge file.

## To tighten

- It merges into `nvmod-profile` (plan 3.5): it edits the plugin list of a profile.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-plugins.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
