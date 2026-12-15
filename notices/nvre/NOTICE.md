<!-- Ported-From: nvre/nvre-record-schemas -->
# Notices of NVRE

Copyright belongs to the NVRE contributors. Its licence is GPL-3.0-or-later (recorded in `ports/sources.toml`), the text
in `LICENSE` here. The layout files below carry its record layouts as data, merged with those of NVForever; they are
GPL-3.0-or-later and each says so in `layouts/README.md`. The rest of the crate is GPL-3.0-only, so the crate states a
combined licence.

| Piece | Taken from (commit `f77966517d914ec3c8956568763af9b1ff59608d`) | Lives here | Ledger entry |
| --- | --- | --- | --- |
| record layouts (subrecord fields, enum values, flag bits, header flag names) with their confidence and origin | `schemas/base/shared.json`, `schemas/fnv/*.json` (except `object_window.json`), `schemas/fo3/fo3.json`, `schemas/fo3/header_flags.json` | `crates/nvdata-records/layouts/fnv/`, `crates/nvdata-records/layouts/fo3/` | `ports/ledger/nvre/nvre-record-schemas.toml` |

Not taken: the free text notes of the schemas, `schemas/base/pages.json` and the `object_window.json` files (user
interface descriptions), the layouts of other games (`fo4`, `skyrim*`, `nif`), and the subrecords whose layout needs a
shape this repository's format does not have (`count_field`, `switch_on`, `expose`).

Where a layout says it comes from a public definition (xEdit, a public format document) or a reading of the player's own
data files, that origin is kept per subrecord in the data. Nothing taken names the game's program, a decompilation or
debug symbols as its origin.
