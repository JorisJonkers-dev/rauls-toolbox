---
id: person-files
spec: actors/looks-of-a-person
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

# Observation: which files a person is put together from and moves by

## Question

Which file is the model of a person, which one shades the body, from which folder do the paths count, and which files do people move by?

## Hypothesis

The model of a person is a skeleton. The part 3 of a body is an EGT file. Models count from `meshes` and textures from `textures`. People move by the files in the folder `locomotion` beside the skeleton, women by those in its subfolder `female` where there is one: `mtidle`, `mtforward`, `mtbackward`, `mtleft` and `mtright`, and the same with `mtfast` for running.

## Tried above

- rung 1: searched for lists of the files. Posts name `mtidle.kf`, `mtforward.kf` and `mtfastforward.kf` and the subfolder. Nothing on the others.
- rung 2: the player can count the answers in the data files with the readers of this project, by names alone.

## Inputs

The player's data files, read as data: the path of the model of each record of a person, the ending of the path of the part 3 of each race, whether each path names a file when it is counted from the two folders, and whether each of the named files of movement is in the archives. Then the original game with a plugin of this project's own and a changed copy of each file of movement, made by code, in which one arm is up.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| path_kind | enum | none | The ending of the file name of the model and of the part 3 |
| found | count | none | How many paths name a file when counted from the folder |
| not_found | count | none | How many do not |
| file | enum | none | Which file of movement was changed |
| does | enum | none | What the person did when the arm was up |

## Expected

Every person names a file of the kind NIF with bones and no shapes. The part 3 ends in EGT. All paths are found. Each file is played while a person does what its name says.

## Proved wrong by

A model with shapes, a path that is found from another folder alone, or a person whose arm stays down.

## Result

Not run yet.
