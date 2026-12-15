---
topic: lod-settings-file
system: lod
status: draft
---

# The LOD settings file of a worldspace

## Scope

The small file that says where the grid of distant terrain of a worldspace starts, how wide its steps are and which levels of detail exist. The one saved page describes the file of Skyrim, a later game of the same family, and is very short. Whether New Vegas has a file of this layout is an open question and the last claim is a hypothesis.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Skyrim Mod:LOD Settings File Format | https://en.uesp.net/wiki/Skyrim_Mod:LOD_Settings_File_Format | 2026-11-21 |

## Claims

### C1

- claim: Skyrim keeps one LOD settings file per worldspace, named after the worldspace with the extension lod, in the folder lodsettings under the data folder.
- tag: documented
- source: https://en.uesp.net/wiki/Skyrim_Mod:LOD_Settings_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A Skyrim worldspace with distant terrain for which no file of that name exists loose or in an archive.

### C2

- claim: The file of Skyrim is 16 bytes, five numbers in this order: two signed 16-bit numbers, the west edge and then the south edge of the grid; a signed 32-bit number for the step of the grid, which the page ties to a power of two; and two signed 32-bit numbers, the smallest and then the largest size of a block of distant terrain.
- tag: documented
- source: https://en.uesp.net/wiki/Skyrim_Mod:LOD_Settings_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A LOD settings file of Skyrim whose length is not 16 bytes.

### C3

- claim: New Vegas does not read a file of this 16-byte layout; its settings for distant terrain are in a file of another extension and another layout.
- tag: observed
- source: observation:lod-settings-files
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: the only saved page on LOD settings is the one for Skyrim, and it does not mention New Vegas; the saved documents on LOD tools were not part of this session. Rung 2 and 3: not tried. Rung 2: observation:lod-settings-files.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with the extension lod and 16 bytes in the lodsettings folder of the player's New Vegas data, loose or in an archive, that the game reads.

## Open questions

- Byte order of the five numbers: the page does not state it.
- Is the step stored as the exponent or as the power of two itself, and in which unit (cells) are the edges and sizes? The page gives names only.
- Which file holds these settings in New Vegas and what is its layout? Wanted: a public page on the LOD settings file of Fallout 3 or New Vegas.
