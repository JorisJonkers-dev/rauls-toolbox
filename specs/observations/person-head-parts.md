---
id: person-head-parts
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

# Observation: how the parts of a head are put together

## Question

What do the shapes in a file of a hair mean, what do garments on the head do to them, where does a part without bones hang, and what does the colour of the hair do?

## Hypothesis

One shape is for a bare head and one for under a hat, by names that begin with NoHat and Hat. Something on the places 1, 9 or 10 shows the second one. A part without bones hangs from the bone of the head. The colour of the hair is multiplied with the texture of the hair, the beard and the brows.

## Tried above

- rung 1: searched for hair, hats and head parts. Posts name the two shapes and the files beside them, and nothing else.
- rung 2: which names and which bones the files have can be read as data with the readers of this project, without a picture.

## Inputs

First the player's data files, read as data: for each file of a hair the names of its shapes and whether they have bones, as counts. Then the original game with xNVSE and a plugin of this project's own: a made-up hair of two boards of different colours with the two names, on six people who wear nothing, or one garment on the place 0, 1, 9, 10 or 14. A made-up beard without bones on a seventh, 10 units in front of the middle of its file. Two people with a white hair whose records have the colours 200, 100, 50 and 100, 100, 100.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| shape_names | count | none | How many files have shapes with names that begin with each word |
| with_bones | count | none | How many of the shapes have bones |
| place | enum | none | The place of the garment |
| shape_shown | enum | none | Which of the two boards is seen, or none |
| colour | int | none | Red, green and blue of the hair in a picture with white light alone |
| distance | float | units | How far the beard is from the bone of the head |

## Expected

Every file of a hair has both names. The board of the bare head is seen with nothing and with the place 14, the other one with 9 and 10, and none with 0 and 1. The beard is 10 units from the bone of the head and turns with it. The hairs have the colours of the records.

## Proved wrong by

Another board, a hair file with other names, a beard that stays where it is while the head turns, or a colour that is off by more than 10 of 255.

## Result

Not run yet.
