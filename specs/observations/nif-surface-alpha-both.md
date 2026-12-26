---
id: nif-surface-alpha-both
spec: nif/surfaces
rung: 3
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

# Observation: a shape that is tested and mixed

## Question

What is drawn of a shape that both tests its alpha and mixes?

## Hypothesis

Nothing below the threshold, and above it the mixture.

## Tried above

- rung 1: the description has a bit for each and no word on both (spec C33).
- rung 2: the files have shapes with both bits and not what comes out.

## Inputs

The original with the script extender. No other mod. The mesh is made by code of this project, with names and textures of its own, and a plugin of the project places it, without a turn, in the middle of an empty room of its own, 200 units before the camera and square to it. The wall behind the mesh is black, and the room has a white light from all sides. The mesh has six squares of 40 units side by side with a white texture. Their alpha is 64, 128 or 192. They mix with the factors 6 and 7, their comparison is 4, the threshold is 100, and three of them have the test on and three have it off. The colour is read from the screen in a local session, at the middle of each square, as three numbers from 0 to 255 whose largest is recorded. Keep no picture. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| square | int | none | Which of the six |
| alpha | int | none | Of the texture, from 0 to 255 |
| test_on | bool | none | Bit 9 of the flags |
| brightness | int | none | From 0 to 255 |

## Expected

With the test on, the square with the alpha 64 is at most 2, and the other two differ by at most 3 from those with the same alpha and the test off.

## Proved wrong by

With the test on, the square with the alpha 64 is brighter than 10, or the one with the alpha 128 differs by more than 20 from that without the test.

## Result

Not run yet.
