# nvmod-catalog

The NVSE plugin catalogue (data/nvse-plugins.toml): loading, validation and lookup.

`nvengine-mods.toml` and the column `[plugin.nvengine]` say how each known Mod stands with the engine of this project: works, works in
part, built in, not needed, only with the original game, or not known (`our_engine.rs`). The top of the file has the rules for a row. To
add one: a public page, a reason, and the rows of `catalogue/nvengine/` that it hangs on. The tests read those rows, so "built in" on a
row that is not done fails.

Role: domain. It loads the shipped catalogue and the overlay files given to it as text. Reading the player's `catalogue.d` folder moved to `nvmod-instance` (`CatalogOverlayDir`, `config_dir`).

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-catalog.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
