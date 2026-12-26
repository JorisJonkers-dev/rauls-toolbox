---
id: nif-surface-gloss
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

# Observation: how gloss and glossiness make a spot of light

## Question

How bright and how large is the spot of a light, by the gloss of the texture, the glossiness of the material and the flag for specular light?

## Hypothesis

The brightness is that of the light times the gloss; the glossiness makes the spot smaller; without the flag there is none.

## Tried above

- rung 1: the manual of the Blender add-on says that a larger glossiness makes a smaller spot. No page has the rule (spec C27).
- rung 2: the files have the numbers and not what follows from them.

## Inputs

The original with the script extender. No other mod. The mesh is made by code of this project, with names and textures of its own, and a plugin of the project places it, without a turn, in the middle of an empty room of its own, 200 units before the camera and square to it. It has eight squares of 40 units in a row with a black texture and directions straight out of it, so that only the spot is seen. A single white lamp stands at the camera, and there is no other light. The camera moves from square to square, so that the spot is always in the middle. The squares differ as the columns say: the gloss of the texture is 255, 128 or 0, the glossiness 10 or 100, the flag on or off. The colour is read from the screen in a local session, at the middle of each square, as three numbers from 0 to 255 whose largest is recorded. Keep no picture. The width is the number of pixels in the row through the middle that are brighter than half of the middle. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| square | int | none | Which of the eight |
| gloss | int | none | Alpha of the directions, from 0 to 255 |
| glossiness | float | none | Of the material |
| flag_on | bool | none | Bit 0 of the first flags |
| middle | int | none | Brightness in the middle, from 0 to 255 |
| width | count | pixels | Width of the spot |

## Expected

With the flag, `middle` at a gloss of 255 is larger than at 128, and at 0 it is at most 2. `width` at a glossiness of 100 is less than half of that at 10. Without the flag `middle` is at most 2.

## Proved wrong by

With the flag, a gloss of 0 has a `middle` above 10, or `width` is not smaller at 100; or without the flag `middle` is above 10.

## Result

Not run yet.
