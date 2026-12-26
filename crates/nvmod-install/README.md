# nvmod-install

Installs a Mod from an archive into an nvmod Instance: extraction, FOMOD inference, profile files, journal and rollback.

Role: service. It installs a Mod from an archive: extraction, FOMOD inference, profile files, journal and rollback. Nine of its thirteen files do input and output.

Edge files: `src/extract.rs`, `src/lib.rs`, `src/lifecycle.rs`, `src/lifecycle/overwrite.rs`, `src/mods.rs`, `src/other_game.rs`, `src/profiles.rs`, `src/saved.rs`, `src/session.rs`.

## To tighten

- Split, by the plan, into `nvmod-install` (the FOMOD rules, `fomod.rs`, `groups.rs`, `lists.rs`, `deactivated.rs`) and `nvmod-archive` (an adapter over `zip`, `sevenz-rust2`, `rars` and the other archive formats, `extract.rs`).

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-modinstall.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
