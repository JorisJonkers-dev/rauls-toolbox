# nvdata-ini

Read-only INI reader for `ModOrganizer.ini`, `meta.ini` and `settings.ini` (Qt `QSettings` files): sections, keys and Qt strings. It never writes; the line-by-line editor of a mod's `meta.ini` is `nvmod-mo2`.

Role: domain. It takes text; no input and output.

Moved from `nvmod-formats` (`ini.rs`), which was split by what is general (ledger `ports/ledger/nvmod-rs/nvmod-formats.toml`). See [docs/components/nvdata.md](../../docs/components/nvdata.md).
