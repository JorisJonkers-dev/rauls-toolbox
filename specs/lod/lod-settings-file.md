---
topic: lod-settings-file
system: lod
status: draft
---

# The LOD settings file of a worldspace

## Scope

The small file that says where the grid of distant terrain of a worldspace starts, how wide its steps are and which levels of detail exist. One saved page describes the file of Skyrim, a later game of the same family, and is very short. A guide says a little about the file of New Vegas. Its layout is counted in all files of both games (claim C5).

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

### C5

- claim: A settings file of New Vegas and Fallout 3 is 24 bytes, low byte first: the lowest and the highest level as 32-bit numbers, a width in cells as a 32-bit number, the south-west and the north-east pair of cell coordinates as four signed 16-bit numbers, and a last 32-bit number. In all 53 files the width is the smallest power of two that is not below the larger difference between the two pairs, the terrain blocks start whole levels from the south-west cell and stay inside the square of that width, the named levels are those of the terrain blocks where there are any, and the last number is the level of the object blocks where there are any. The north-east pair is often one past the last cell and is not a reliable bound of the cells.
- tag: observed
- source: observation:lod-settings-numbers
- method: counted in the owner's data files, read as data; the rules were written after the numbers were seen
- tried: rung 1: no page gives the layout. Rung 2: observation:lod-settings-field-layout, refuted, and observation:lod-settings-numbers.
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A settings file of either game, or one that the editor writes, that breaks one of these rules.

## Open questions

- Byte order of the five numbers: the page does not state it.
- Is the step stored as the exponent or as the power of two itself, and in which unit (cells) are the edges and sizes? The page gives names only.
- What does the game do with each of the 24 bytes of the file of New Vegas? Claim C5 says how the numbers stand in the files, not which of them are read. The request is [lod-settings-field-meaning](../observations/lod-settings-field-meaning.md).
