---
id: lod-settings-field-meaning
spec: lod/lod-settings-file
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

# Observation: what the game does with each field of a dlodsettings file

## Question

Which fields of the settings file of a worldspace change which blocks of distant terrain the original loads, and what does each change do?

## Hypothesis

The lowest and the highest level bound the levels that are loaded. The south-west cell and the width set the area in which blocks are looked for. The north-east cell is not used. The last number is the level of the blocks of distant objects.

## Tried above

- rung 1: one guide says that the file holds the south-west cell and that the names of the blocks need it (specs/lod/lod-settings-file.md C4). No page says what the game does with the file.
- rung 2: the layout is known from two files only. The request lod-settings-field-layout checks it against all files. Values cannot show what the game does with them.

## Inputs

**Not before the layout is known.** Build no test file until the request lod-settings-field-layout is done. The fields below are those of its hypothesis. If it finds another layout, rewrite this request first.

The unmodified original without the script extender and without any mod or plugin but the test plugin of this project. The test plugin has one flat worldspace of 64 by 64 cells, south-west cell -32, -32, with distant terrain and object blocks made by code for the levels 4, 8, 16 and 32. The settings file is a loose file made by code; no file of the game is used or changed. All blocks lie loose, so that their opening can be seen from outside.

What is measured is which block files the game opens, seen with the file watch of the operating system. Note only the level and the position from the file names, for files that exist and, where the watch shows them, for files that are asked for and missing. Nothing inside the program is read.

Calibrate the watch first: enter a test cell with one loose mesh of this project and check that the watch shows it, and that it does not show a second loose mesh that no object uses.

The base case has the values that the layout request finds for a worldspace of this size: lowest level 4, highest level 32, width 64, corners -32, -32 and 31, 31, and the last number that most files of the game have. It must open terrain blocks of more than one level, and object blocks, or the cases below say nothing.

Cases 1 to 6 use files that agree with themselves: the width is the difference of the corners plus one, as the layout request expects of every file of the game.

1. Lowest level 8.
2. Highest level 16, then 8.
3. The south-west quarter: width 32, north-east cell -1, -1.
4. The north-east quarter: width 32, south-west cell 0, 0.
5. Last number 8, then 16.
6. No settings file at all.

Cases 7 to 9 change one of the three numbers that belong together, to tell them apart. Such a file contradicts itself, and the game may refuse it:

7. Width 32, both corners unchanged.
8. South-west cell 0, 0, the rest unchanged.
9. North-east cell -1, -1, the rest unchanged.

For each case start the game and move the player with the console to three places in turn: the middle of the worldspace, the cell -16, -16 and the cell 16, 16. Wait 30 seconds at each. Run each case three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | int | none | Number of the case, 0 for the base case |
| place | enum | none | The middle, the south-west or the north-east quarter |
| terrain_blocks | count | blocks | Terrain blocks opened, per level |
| object_blocks | count | blocks | Object blocks opened, per level |
| west_cell | int | cells | Smallest x among the opened blocks, per level |
| south_cell | int | cells | Smallest y among the opened blocks, per level |
| missing_asked | count | files | Files asked for that do not exist |
| game_ended | bool | none | Whether the game stopped |
| file_refused | bool | none | Whether no terrain block at all is opened at any place, as in case 6 |

## Expected

Each case is compared with the base case:

| Case | Changed | Expected |
| --- | --- | --- |
| 1 | lowest level | no terrain block of level 4 is opened |
| 2 | highest level | no terrain block above the new level is opened |
| 3 | width and north-east cell | all opened blocks lie in the cells -32 to -1 |
| 4 | width and south-west cell | all opened blocks lie in the cells 0 to 31 |
| 5 | last number | object blocks of the new level are opened, and none of the old one |
| 6 | no file | no distant terrain is opened |
| 7 | width alone | the blocks of case 3, or the file is refused |
| 8 | south-west cell alone | no block west or south of 0, 0 is opened, or the file is refused |
| 9 | north-east cell alone | the blocks of the base case, or the file is refused |

## Proved wrong by

First see whether the file is refused. A refused file never refutes a field: it only shows that the game does not take this file.

- Refused in case 7, 8 or 9: the game compares the width with the corners. Cases 3 and 4 then show what the three numbers do together, and which of them counts stays open.
- Refused in case 1, 2, 3, 4 or 5: the game asks something of the file that is not known yet. The case says nothing; write a new request.

For files that are not refused, each field is judged on its own, and one refuted field does not refute the others:

- Lowest level, highest level and last number, in the cases 1, 2 and 5: the same blocks are opened as in the base case, or the change is another one than expected.
- The area, in the cases 3 and 4: blocks outside the quarter are opened, or none inside it.
- The width, in case 7, and the south-west cell, in case 8: the same blocks are opened as in the base case, or the change is another one than expected.
- The north-east cell, in case 9: other blocks are opened than in the base case. The same holds when case 7 opens the quarter of case 4: then the area is counted from the north-east cell, and the width is not refuted.
- The file as a whole, in case 6: distant terrain is opened without it.

## Result

Not run yet.
