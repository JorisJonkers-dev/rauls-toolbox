# nvdata-fos

The original game's save format (`.fos`), read only: enough of the header to list a save (number, player) and its plugin list. The layout is an unverified assumption (see the module documentation); a truncated or hostile file is an error, never a panic.

Role: service. Only `src/savegame.rs` does input and output (it reads a save from a path); the parsing is over bytes.

Edge files: `src/savegame.rs`.

Moved from `nvmod-formats` (`savegame.rs`), which was split by what is general (ledger `ports/ledger/nvmod-rs/nvmod-formats.toml`). See [docs/components/nvdata.md](../../docs/components/nvdata.md).
