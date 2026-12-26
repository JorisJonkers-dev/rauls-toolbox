---
id: nif-surface-environment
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

# Observation: what weakens the picture of the surroundings

## Question

Where a set has no mask, does the gloss weaken what a surface mirrors?

## Hypothesis

Yes. With a mask only the mask does.

## Tried above

- rung 1: the names of the slot and of the flags do not say it. Forums tell of it, which are no source (spec C24).
- rung 2: the files have sets with and without a mask, and not what follows.

## Inputs

The original with the script extender. No other mod. The mesh is made by code of this project, with names and textures of its own, and a plugin of the project places it, without a turn, in the middle of an empty room of its own, 200 units before the camera and square to it. The room has a white light from all sides and nothing else. The mesh has six squares of 40 units side by side with a black texture and directions straight out of it. All have bit 7 of the first flags, a scale of 1 and a map of the surroundings that is white on all six sides; bit 0 of the first flags is off. They differ as the columns say: the gloss is 255 or 0, and the mask is missing, black or white. The colour is read from the screen in a local session, at the middle of each square, as three numbers from 0 to 255 whose largest is recorded. Keep no picture. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| square | int | none | Which of the six |
| gloss | int | none | Alpha of the directions, from 0 to 255 |
| mask | enum | none | missing, black or white |
| brightness | int | none | From 0 to 255 |

## Expected

Without a mask the square with the gloss 255 is brighter than 100 and the one with 0 at most 2. With the white mask both are brighter than 100, and with the black one both are at most 2.

## Proved wrong by

Without a mask the square with the gloss 0 is brighter than 10, or with the white mask the two squares differ by more than 10.

## Result

Not run yet.
