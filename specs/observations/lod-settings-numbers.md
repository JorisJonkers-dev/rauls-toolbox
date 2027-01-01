---
id: lod-settings-numbers
spec: lod/lod-settings-file
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2027-01-01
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

# Observation: how the numbers of a dlodsettings file follow from each other

## Question

Which rules do the width, the levels and the last number of the 24-byte settings files of both games follow?

## Hypothesis

The width is the smallest power of two that is not below the larger of the two differences between the north-east and the south-west pair. The named levels are the levels of the terrain blocks. The last number is the level of the object blocks. No terrain block leaves the square of the width that starts at the south-west cell, and every block starts a whole number of its own levels from that cell.

This hypothesis was written after the numbers of the same files had been seen, when [lod-settings-field-layout](lod-settings-field-layout.md) was refuted. So it says that the rules hold in all these files, not that they predicted anything.

## Tried above

- rung 1: no page gives the order or the size of the fields (specs/lod/lod-settings-file.md C4).
- rung 2: observation:lod-settings-field-layout refuted the width that follows from corners that are both included.

## Inputs

The test of [lod-settings-field-layout](lod-settings-field-layout.md), with the same files. Layout, all low byte first: unsigned 32-bit numbers at 0 (lowest level), 4 (highest level) and 8 (width), signed 16-bit numbers at 12 and 14 (south-west cell x and y) and at 16 and 18 (north-east x and y), and an unsigned 32-bit number at 20.

Set `NVENGINE_GAME_DATA` (New Vegas) and `NVENGINE_GAME_DATA_FO3` (Fallout 3), then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(follow_one_layout)'`. The test fails when one of the first three rules below does not hold for a file, or when a file is not 24 bytes long; it counts the others.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| width_rule | count | files | Files whose width follows the power-of-two rule |
| levels_rule | count | files | Files with terrain blocks whose levels are the named ones |
| object_rule | count | files | Files with object blocks of one level that is the last number |
| blocks_in_square | count | blocks | Terrain blocks inside the square of the width |
| blocks_on_grid | count | blocks | Terrain blocks that start whole levels from the south-west cell |
| past_the_range | count | files | Files whose north-east pair is one past the largest cell and whose south-west pair is the smallest |
| quarter_rule | count | files | Files whose highest level is a quarter of the width, and at least 4 |

## Expected

The first five rules hold for every file and block; the test fails on the first three and counts the fourth and fifth. The last two are only counted.

## Proved wrong by

A file or a terrain block that breaks one of the first five rules.

## Result

Supported.

| Count | New Vegas | Fallout 3 |
| --- | ---: | ---: |
| `width_rule` | 25 of 25 | 28 of 28 |
| `levels_rule` | 24 of 24 | 15 of 15 |
| `object_rule` | 24 of 24 | 28 of 28 |
| `blocks_in_square` | 3,533 of 3,533 | 2,231 of 2,231 |
| `blocks_on_grid` | 3,533 of 3,533 | 2,231 of 2,231 |
| `past_the_range` | 20 of 25 | 15 of 28 |
| `quarter_rule` | 25 of 25 | 27 of 28 |

Of the terrain blocks, 3,498 (New Vegas) and 2,011 (Fallout 3) hold ground before the north-east pair; the others lie past it. Blocks that start at a multiple of their level counted from cell 0 are fewer (3,200 and 1,396), so the grid of a worldspace starts at its south-west cell. Which of these numbers the game reads is not decided by data: [lod-settings-field-meaning](lod-settings-field-meaning.md).
