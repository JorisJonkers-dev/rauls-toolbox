---
id: archive-file-size-bit
spec: bsa/archive-layout
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: whether the game reads the size bit that turns the compression of one file round

## Question

Does the original honour bit 0x40000000 of the size field of a file record: is a file with the bit set read as compressed in an archive without flag 0x4, and as uncompressed in one with it?

## Hypothesis

Yes. The bit turns the default of the archive round for that one file, and it is not counted as part of the size.

## Tried above

- rung 1: the pages for versions 103 and 104 state the bit (specs/bsa/archive-layout.md C12). Neither gives an example from New Vegas.
- rung 2: observation:archive-layout-and-compression found the bit set in 0 of 182,177 files of New Vegas and 0 of 159,155 of Fallout 3, so the shipped archives cannot show it.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. JIP LN and JohnnyGuitar are left out on purpose: they look files up in archives by themselves, and JIP LN can change the order of archives, so they cannot be the measure here. Archive invalidation is off and no file under test is present as a loose file.

The readout is a height, so nobody has to look at the picture. Each mesh made for this request is a flat slab with collision, and its top lies at a height of its own above the floor of the test cell. The floor is a loose mesh of this project at height 0. For one reading, move the player to a marker above the slab, wait 5 seconds, and let the capture plugin record the height that GetPos gives for the player. The height tells which file the game read; 0 means that it used no mesh.

Two archives made by code, version 104, both named in the archive list of the settings file: D without flag 0x4 and E with it. An archive in the list has a name that begins with the name of no plugin, and stands behind the archives of the game itself. The test plugin has the base master, holds the cell, and has no archive of its own. The eight slabs have eight different paths, so it does not matter here which of two archives wins a file. Each archive holds four, 10, 20, 30 and 40 units high in D and 50, 60, 70 and 80 in E:

1. Bit clear, stored as the archive says. This is the calibration: its height must be read, or the run says nothing about this archive.
2. Bit set, stored the other way round: compressed in D, uncompressed in E.
3. Bit set, but stored as the archive says. The bit is then wrong on purpose.
4. Bit clear, but stored the other way round. The missing bit is then wrong on purpose.

The test plugin has one interior cell per case and archive. Start the game anew for each, enter the cell with the console and take the reading. A wrongly read mesh may end the game; a game that ends is a result. Run each case three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| archive | enum | none | D or E |
| case | int | none | 1 to 4 as in the list |
| height_in_file | float | units | Height of the slab in the archive |
| height_read | float | units | Height the player stands at, 0 when the game used no mesh |
| game_ended | bool | none | Whether the game stopped while the cell loaded |

## Expected

Cases 1 and 2 give the height of their slab for both archives. Cases 3 and 4 give 0, or end the game.

## Proved wrong by

Any pattern but the first. A case works when its height is read in all three runs. Judge D and E apart: the bit may work in one direction only.

| Cases that work, besides case 1 | What it means |
| --- | --- |
| 2 | The hypothesis holds. |
| 3 | The bit is ignored; the flag of the archive decides for every file. |
| none | A file with the bit set cannot be read at all; for the others the flag of the archive decides. |
| 4 | The game tells from the data whether a file is compressed, and cannot read a file with the bit set. |
| 2, 3 and 4 | The game tells from the data whether a file is compressed; the bit does not matter. |
| 2 and 4 | With the bit clear the game tells from the data; with the bit set it does as the pages say. |
| 2 and 3 | With the bit set the game tells from the data; with the bit clear the flag of the archive decides. |
| 3 and 4 | None of these rules. Write a new request. |

## Result

Not run yet.
