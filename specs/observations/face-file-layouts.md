---
id: face-file-layouts
spec: faces/face-files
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

# Observation: whether the files of faces are as their maker describes them

## Question

Do the files `.egm`, `.egt`, `.tri` and `.ctl` of the two games have the layout of the public page, with 50, 30 and 50 modes, and which of the two layouts of a `.ctl` file do they have?

## Hypothesis

All of them, to the last byte.

## Tried above

- rung 1: the page of the maker describes the files and names no game; another page shows the numbers of one file of Oblivion (spec C2, C9, C12, C15). How to tell the two layouts of a `.ctl` file apart is not said (C17), nor what the number of a named vertex counts (C7).

## Inputs

Run `cargo xtask game-data -- -E 'test(game_data_observed_faces_and_trees)'` on a machine that has the game, with the variables that [the page of the lane](../../docs/features/game-data-lane.md) names. The test reads the files as data and prints counts under fixed words: no name of a file and none of its bytes. It reads each file in an archive or loose with `nvdata-face`. It needs five archives of each game that it is given; loose files are read and do not count for that.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| `<kind>.read` | count | files | Files that were read |
| `<kind>.loose` | count | files | Files that were found outside of the archives |
| `<kind>.refused.<why>` | count | files | Files that were refused, by reason |
| `archive.refused.<why>`, `<kind>.not_extracted.<why>` | count | files | Archives that could not be opened, and files that could not be taken out of one, by reason |
| `<kind>.behind_the_end.<much>` | count | files | Files with bytes behind what is described |
| `<kind>.symmetric.<n>`, `<kind>.asymmetric.<n>` | count | files | Files with so many modes; of the shape in a `.ctl` file |
| `<kind>.basis.<number>` | count | files | Files by their basis; of the shape in a `.ctl` file |
| `ctl.layout.<older or newer>` | count | files | Files by the layout that they were read by |
| `tri.named_vertex.<there or not_there>` | count | vertices | Vertices with a name whose number is that of a vertex of the mesh, counted from 0, or is not |
| `tri.expression.<name>` | count | expressions | Expressions with a name that public pages list; all others together |
| `head.vertices.<as_many or other>` | count | heads | Heads in an archive whose `.egm` has as many vertices as the `.tri` with its targets |

## Expected

Nothing is refused and nothing follows the end. All `.egm` have 50 and 30 modes and all `.egt` 50 symmetric ones. All heads have as many vertices. The asymmetric modes of an `.egt`, the bases, the layout of a `.ctl` file and the named vertices are only counted: nothing public says what they should be.

## Proved wrong by

A file that is refused, bytes behind the end, or another number of modes. An archive or a file that cannot be read makes the test fail too, because nothing is known of it then. The size of the file in the private report leads to it.

## Result

Not run yet.
