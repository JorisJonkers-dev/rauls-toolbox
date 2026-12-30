# nvdata-ini

Read-only INI reader for `ModOrganizer.ini`, `meta.ini` and `settings.ini` (Qt `QSettings` files): sections, keys and Qt strings. It never writes; the line-by-line editor of a mod's `meta.ini` is `nvmod-mo2`.

`DefaultLand` is what the ini files of a game name for land without a texture. The engine and the generator of far land (`lodwright-gen`) both read it here.

Role: domain. It takes text; no input and output.

Moved from `nvmod-formats` (`ini.rs`), which was split by what is general (ledger `ports/ledger/nvmod-rs/nvmod-formats.toml`). See [docs/components/nvdata.md](../../docs/components/nvdata.md).
