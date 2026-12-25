# raul-modlist

Mod lists: the `raul-modlist/1` format (a file of references that names mods, where to get each one and in what order they go), its parser and validation, the install plan, and the lists Raul carries (`lists/`). No component is linked and no mod data is held, so it builds and tests on its own.

Role: service; the files that read and write are its edge, named in `Cargo.toml`. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-modlist.toml`). See [docs/components/raul.md](../../docs/components/raul.md).
