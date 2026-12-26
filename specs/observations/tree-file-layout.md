---
id: tree-file-layout
spec: trees/tree-files
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: whether the trees of the games are made of the sections that are described

## Question

Can every `.spt` file of the two games be read to its end by the public list of sections, does a number of points stand in front of the points of a curve, and do the numbers of vertices count from 0?

## Hypothesis

Yes to all three.

## Tried above

- rung 1: the page lists the sections of another version of the program from its example files, does not say how wide a number is, shows no curve as it stands in the file, and does not say where the numbers of vertices start (spec C3 to C8, C11, C12).

## Inputs

Run `cargo xtask game-data -- -E 'test(game_data_observed_faces_and_trees)'` on a machine that has the game, with the variables that [the page of the lane](../../docs/features/game-data-lane.md) names. The test reads the files as data and prints counts under fixed words: no name of a file and none of its bytes. It reads each file in an archive or loose with `nvdata-tree`. An archive that cannot be opened and a file that cannot be taken out of one make the test fail, with the reason.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| `spt.sections_read` | count | files | Files whose sections were read to the last byte |
| `spt.read` | count | files | Of these, files that have all that every tree has |
| `spt.refused.unknown.<number>.after.<number>` | count | files | Files with a section that is not described, and the one before it |
| `spt.refused.<why>` | count | files | Files that were refused for another reason, with the sections |
| `spt.left_out.<number>` | count | sections | Sections without a meaning |
| `spt.leaf_mesh.corners.<there or not_there>` | count | meshes | Meshes of leaves of which all corners are vertices of the mesh, counted from 0, or not all |
| `spt.curve.<form>` | count | curves | Curves with one number in front of the points, with none, or neither |
| `spt.curve.words_in_front.<n>` | count | curves | Curves by the words between their name and the brace |

## Expected

All files are read. All curves have three words between their name and the brace, and one number in front of the points. All corners of the meshes are there.

## Proved wrong by

A file that is refused, or a mesh with a corner that is not there: then the numbers may start at 1. If all are refused as `bad_magic`, the numbers are not of 32 bits or not little endian.

## Result

Not run yet.
