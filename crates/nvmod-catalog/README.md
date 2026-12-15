# nvmod-catalog

The NVSE plugin catalogue (data/nvse-plugins.toml): loading, validation and lookup.

Role: domain. It loads the shipped catalogue and the overlay files given to it as text. Reading the player's `catalogue.d` folder moved to `nvmod-instance` (`CatalogOverlayDir`, `config_dir`).

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-catalog.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
