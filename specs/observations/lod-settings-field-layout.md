---
id: lod-settings-field-layout
spec: lod/lod-settings-file
rung: 2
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

Not run yet.
