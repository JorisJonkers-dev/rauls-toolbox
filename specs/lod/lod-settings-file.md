---
topic: lod-settings-file
system: lod
status: draft
---

# The LOD settings file of a worldspace

## Scope

The small file that says where the grid of distant terrain of a worldspace starts, how wide its steps are and which levels of detail exist. One saved page describes the file of Skyrim, a later game of the same family, and is very short. A guide says a little about the file of New Vegas. Its layout is known only as a reading of two files, which the open questions name.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Skyrim Mod:LOD Settings File Format | https://en.uesp.net/wiki/Skyrim_Mod:LOD_Settings_File_Format | 2026-11-21 |
| Nexus Mods Wiki, LOD Generation For New Vegas and Fallout 3 | https://wiki.nexusmods.com/index.php?title=LOD_Generation_For_New_Vegas_and_Fallout_3&oldid=40231 | 2026-11-21 |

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

### C4

- claim: In Fallout 3 and New Vegas each worldspace with distant terrain has a file named after it with the extension dlodsettings in the folder LODSettings. The editor writes it when it builds the distant terrain. It holds the cell coordinates of the south-west corner of the worldspace, which the names of the block files need to line up with the terrain. The page also says that the tool it describes for making distant objects skips a worldspace without the file.
- tag: documented
- source: https://wiki.nexusmods.com/index.php?title=LOD_Generation_For_New_Vegas_and_Fallout_3&oldid=40231
- method: read; page last edited 2018-11-15, saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A settings file made by the editor for a worldspace whose south-west cell does not occur in the file.

## Open questions

- Byte order of the five numbers: the page does not state it.
- Is the step stored as the exponent or as the power of two itself, and in which unit (cells) are the edges and sizes? The page gives names only.
- What do the 24 bytes of the file of New Vegas mean (claims C3 and C4)? No public page gives the layout. A reading of two files is in [the notes of lodwright](../../docs/components/lodwright/spec/lod-settings.md): lowest level, highest level, width in cells, south-west cell, north-east cell and a last number. The first number is 4 in all 53 files of both games; the last is 4 in these two files, and nothing is recorded about it for the others. The request [lod-settings-field-layout](../observations/lod-settings-field-layout.md) checks it against all files, and [lod-settings-field-meaning](../observations/lod-settings-field-meaning.md) asks after that what the game does with each field.
