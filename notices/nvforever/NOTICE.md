<!-- Ported-From: nvforever@fe9e966b4c576b2809a0fd732417b2bf523808e7 LICENSE, LEGAL.md#licence -->
# Notices of NVForever

Copyright belongs to the NVForever contributors (its `LEGAL.md`, section "Licence"). Its licence is GPL-3.0-or-later,
the text in `LICENSE` here. The files below carry its code, adapted, and keep its licence line
(`SPDX-License-Identifier: GPL-3.0-or-later`), a `Ported-From:` line and the copyright line above. The rest of the
crates they sit in is GPL-3.0-only, so each of those crates states a combined licence.

| Piece | Taken from (commit `fe9e966b4c576b2809a0fd732417b2bf523808e7`, version 0.9.2) | Lives here | Ledger entry |
| --- | --- | --- | --- |
| zlib decoding, prefix reader, stored encoder | `crates/fnv-inflate/src/lib.rs`, `crates/fnv-inflate/tests/vectors.rs` | `crates/nvdata-inflate/` | `ports/ledger/nvforever/nvforever-inflate.toml` |
| plugin container: records, groups, subrecords, compressed bodies, writer | `crates/fnv-esm/src/raw.rs`, `crates/fnv-esm/src/plugin.rs`, `crates/fnv-esm/tests/synthetic.rs` | `crates/nvdata-esm/src/container/`, `crates/nvdata-esm/src/plugin.rs`, `crates/nvdata-esm/tests/container_files.rs` | `ports/ledger/nvforever/nvforever-esm-container.toml` |
| script bytecode model and decoder, script units, canonical text, remote-script index | `crates/fnv-script/src/{decode,ir,unit,table,decompile,resolve}.rs` (commit `ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836`, version 0.9.2) | `crates/nvdata-script/src/{decode,ir,unit,table,decompile,resolve}.rs`, `crates/nvdata-esm/src/script_units.rs` | `ports/ledger/nvforever/nvforever-script-decode.toml` |
| record schemas: model, loader, typed decode, encode, and the layouts of `schemas/fnv` | `crates/fnv-esm/src/{schema,decode,encode}.rs`, `schemas/fnv/*.json` (commit `ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836`, version 0.9.2) | `crates/nvdata-records/src/{schema,decode,encode}.rs`, `crates/nvdata-records/layouts/` | `ports/ledger/nvforever/nvforever-records-schema.toml` |

Nothing from the vendored folders of NVForever was taken. Nothing in it comes from the game: its own charter says its
fixtures are generated.
