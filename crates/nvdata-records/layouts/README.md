<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Record layouts

One JSON file per record type, `fnv/<signature>.json` (lower case), plus `fnv/_common.json` for the subrecords any
record type may hold, and `fo3/<signature>.json` for the records whose layout differs in Fallout 3 (a replacement is
whole). The build embeds the folders; nobody keeps a list.

The data was taken from two projects, both GPL-3.0-or-later (notices in `notices/`): the schemas of NVForever 0.9.2
(`schemas/fnv`) and of NVRE (`schemas/base`, `schemas/fnv`, `schemas/fo3`), and is merged here:

- Every subrecord keeps the confidence each source gave it and where that source says the layout comes from:
  `xedit` (the public record definitions of xEdit), `fopdoc` (a public format document) or `own_reading` (a reading of
  the player's own data files). Free text notes of the sources are not taken; some name records of the game.
- Where the two sources give the same layout, the entry lists both. Where they differ, the entry keeps NVRE's
  layout (measured against all shipped masters of both games) as the main one and NVForever's under `alternatives`, both
  with a confidence lowered by one step. The decoder uses the main one.
- NVRE writes some layouts in forms this format does not have (`count_field`, `switch_on`, `expose`). Those subrecords
  are taken from NVForever where it has them, and left out where it has not.
- The editor pages and object window descriptions of NVRE are not taken (they describe a user interface).

Format: `nvdata.records/1`, documented in `src/schema.rs`.
