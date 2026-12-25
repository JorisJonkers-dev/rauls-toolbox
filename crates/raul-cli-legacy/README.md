# raul-cli-legacy

The program `raul-legacy` drives nv-rs until `raul play` can start that engine: `run` plays a Profile on it, `bench` measures, `stability` visits a list of places, and `scene` makes pictures. Every other word of the old command line is refused with the command of `raul` that does it. The library is `raul_cli_legacy`.

`scene`, `stability` and `bench game` need the scene library of the engine, which is not in this repository; they are behind the cargo feature `scene`, which is off and cannot be turned on yet.

Role: app. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-cli-legacy.toml`). See [docs/components/raul.md](../../docs/components/raul.md).
