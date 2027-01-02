---
id: lod-settings-field-layout
spec: lod/lod-settings-file
rung: 2
status: refuted
requested-by: JorisJonkers-dev
date: 2026-12-24
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: lane-report-game-data-observed
runs: 2
reproduced-by: none
---

# Observation: whether one layout fits every dlodsettings file of the two games

## Question

Do all 53 files with the extension dlodsettings follow one layout of eight fields: lowest level, highest level, width in cells, south-west cell x and y, north-east cell x and y, and a last number?

## Hypothesis

Yes: three 32-bit numbers, four signed 16-bit numbers and one 32-bit number, all low byte first. The width is the north-east x minus the south-west x plus one, and both levels are powers of two from 4 to 32.

## Tried above

- rung 1: one guide says that the file holds the south-west cell (specs/lod/lod-settings-file.md C4). No page gives the order or the size of the fields. The page for Skyrim describes another layout of 16 bytes.
- rung 2, earlier, all files: observation:lod-settings-files counted 25 files of New Vegas and 28 of Fallout 3, all 24 bytes. The first 32-bit word is 4 in every one of them. For the other five words it wrote down only which kinds of value occur, not what the last word is.
- rung 2, earlier, two files: the notes of lodwright (docs/components/lodwright/spec/lod-settings.md) hold the values of two files read with this layout, and mark the reading as not verified. The first number is 4 in both, which agrees with the count above, and the last number is 4 in both as well. That the last number is 4 is known for these two files only.

## Inputs

Read every file with the extension dlodsettings in the New Vegas and Fallout 3 roots, loose or in an archive, as data. Decode each with the layout above. For each file find the worldspace record of the same name in the plugins and take the range of its exterior cells, and list the terrain blocks that the data holds for it, with their level and position from the file name. Record numbers and counts only. Copies that are the same byte for byte count once.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| files_read | count | files | Files per game |
| files_fitting | count | files | Files in which the width equals the difference of the corners plus one |
| first_number | count | files | Files per value of the first number |
| level_pairs | count | files | Files per pair of lowest and highest level |
| last_number | count | files | Files per value of the last number |
| object_block_levels | count | files | Files whose worldspace has object blocks, per level of these blocks |
| blocks_inside | count | blocks | Terrain blocks that lie inside the two corners |
| blocks_outside | count | blocks | Terrain blocks that do not |
| levels_without_blocks | count | files | Files that name a level for which no block exists, or the other way round |
| cells_outside | count | worldspaces | Worldspaces with cells outside the two corners |

## Expected

All files fit, the first number is 4 in all, every block lies inside the corners, and the levels of the blocks are the powers of two between the lowest and the highest level. The last number is not predicted: it is 4 in the two files read so far.

## Proved wrong by

A file whose width does not follow from its corners, a block outside them, or levels that differ from those of the blocks. The value of the last number neither supports nor refutes the layout.

## Result

Run on 2027-01-01. **Refuted**: the numbers are eight and stand where the hypothesis puts them, but the width does not follow from the corners as it says, and the north-east pair is not the last cell. What was seen instead is the request [lod-settings-numbers](lod-settings-numbers.md).

Method: the test `game_data_observed_distant_terrain_settings_follow_one_layout_of_eight_numbers` in `crates/nvdev-systest/tests/game_data_observed_textures.rs`. It reads every `.dlodsettings` file of a game, loose or in an archive (the same name with the same bytes counts once), takes the names of the block files of far land from the same places, and takes the range of exterior cells of the worldspace of that name from the `XCLC` fields of the cells in exterior sub-blocks of every plugin of that game. Set `NVENGINE_GAME_DATA` (New Vegas) and `NVENGINE_GAME_DATA_FO3` (Fallout 3), then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(follow_one_layout)'`. The counts are in the file of the test in the report folder.

| Count | New Vegas | Fallout 3 |
| --- | ---: | ---: |
| `files_read`, all of 24 bytes | 25 | 28 |
| `files_fitting`: width equals the east difference of the corners plus one | 4 | 3 |
| Width equals the north difference plus one | 3 | 4 |
| `first_number` 4 | 25 | 28 |
| `last_number` 4 / 8 | 25 / 0 | 21 / 7 |
| `level_pairs` 4 and 4 / 8 / 16 / 32 | 11 / 7 / 6 / 1 | 14 / 9 / 3 / 2 |
| Files with object blocks of level 4 / 8 (`object_block_levels`) | 24 / 0 | 21 / 7 |
| Terrain blocks | 3,533 | 2,231 |
| `blocks_inside`: wholly inside the corners, both included | 3,412 | 1,910 |
| Blocks across an edge | 121 | 150 |
| `blocks_outside`: wholly outside | 0 | 171 |
| `levels_without_blocks`: files with blocks whose levels differ from the named ones | 0 of 24 | 0 of 15 |
| Files without terrain blocks | 1 | 13 |
| `cells_outside`: worldspaces with exterior cells outside the corners | 2 (17 of 43,527 cells) | 9 (24,676 of 48,707 cells) |
| Files whose corners are exactly the cell range | 2 | 0 |

Every file has a worldspace of its name. The two runs gave the same counts.
