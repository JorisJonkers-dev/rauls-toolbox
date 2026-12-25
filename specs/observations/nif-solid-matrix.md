---
id: nif-solid-matrix
spec: nif/solid-shapes
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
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

# Observation: rows and columns of a turned solid shape

## Question

Does the matrix of a turned shape stand on the left of the vector, with the move in numbers 13 to 15 of the file?

## Hypothesis

Yes, and its first three rows are a turn without a scale.

## Tried above

- rung 1: the description gives the order of the sixteen numbers and not on which side the vector stands (spec C21).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take the blocks `bhkTransformShape` and `bhkConvexTransformShape`. Count the numbers 4, 8, 12 and 16 that are not 0, 0, 0 and 1, the matrices with a move in 13 to 15, and those whose nine numbers are no turn to within a hundredth. Then take those that turn and whose body has nothing else in it. The angle has to lie between 20 and 70 degrees or between 110 and 160: a quarter turn gives the same box both ways. The shape has to be more than twice as long along one of its axes as along the others. Compare the box around the shape with the one around what is drawn below the node: with the nine numbers as the hypothesis says, and with rows and columns exchanged. A side fits within a tenth. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| matrices | count | blocks | Turned shapes |
| last_row_other | count | blocks | With another fourth row than 0, 0, 0, 1 |
| with_move | count | blocks | With a move in numbers 13 to 15 |
| no_turn | count | blocks | Whose nine numbers are stretched or mirrored |
| compared | count | blocks | Compared with what is drawn |
| fits | count | blocks | That fit as the hypothesis says |
| fits_exchanged | count | blocks | That fit with rows and columns exchanged |

## Expected

Most matrices have a move there, none is stretched, and nearly all that fit one way fit the first.

## Proved wrong by

Most fit only when exchanged, or many are stretched: then the reader leaves out shapes that it should give.

## Result

Not run yet.
