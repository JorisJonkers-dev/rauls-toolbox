# raul-cli-legacy

The command line of the old Toolbox, as it was: the Toolbox's own commands (`setup`, `detect`, `config`, `update`, `ttw`, `lod`, `addons`, `modlist`, `nexus`, `bench`, `run`, `target`, ...) are handled here and every other command is run by `nvmod-cli` in the same process. The library is `raul_cli_legacy`; the program is `raul-legacy`, because `raul` is the program of `crates/raul`.

It sits beside `raul-cli`, the new command line, which is parsed with clap and has stub commands; the two are not merged (a merge is a redesign). `raul scene` and `raul bench game` need the scene library of the engine, which is not in this repository; they are behind the cargo feature `scene`, which is off and cannot be turned on yet.

Role: app. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-cli-legacy.toml`). See [docs/components/raul.md](../../docs/components/raul.md).
