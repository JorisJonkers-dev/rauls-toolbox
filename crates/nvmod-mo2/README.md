# nvmod-mo2

Mod Organizer 2: reads an MO2 instance, its modlist, `meta.ini`, categories and Wine paths, and imports a profile into an nvmod Instance; never writes to the MO2 instance.

Role: service. `src/instance.rs` and `src/metaini.rs` read files and `src/lib.rs` writes the import; `modlist`, `categories`, `winpath` and `version` parse text.

Edge files: `src/instance.rs`, `src/lib.rs`, `src/metaini.rs`.

The readers came from `nvmod-formats` (deleted); the general ones went to `nvdata-ini`, `nvdata-fos`, `nvdata-text`, `nvdata-loadorder`, `nvdata-esm` and `nvdata-vfs`. `version` (Mod Organizer 2 version strings) has no caller yet.

## To tighten

- The mapping from an MO2 profile to an nvmod profile would be separated from the reads and writes.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-import.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
