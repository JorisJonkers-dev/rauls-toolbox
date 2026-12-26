---
id: nif-surface-glow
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

# Observation: what a glow is made of

## Question

How do the colour of the glow, its multiplier and the glow texture go together?

## Hypothesis

They are multiplied, and the result is added to the light.

## Tried above

- rung 1: no page says how they go together (spec C28).
- rung 2: the files have the three and not the rule.

## Inputs

The original with the script extender. No other mod. The mesh is made by code of this project, with names and textures of its own, and a plugin of the project places it, without a turn, in the middle of an empty room of its own, 200 units before the camera and square to it. The room has no light at all. The mesh has six squares of 40 units side by side with a texture of the colour 128 in all channels. They differ as the columns say: the colour of the glow is 0 or 0.5 in all channels, the multiplier 1 or 2, and the glow texture is missing, black or white. The squares are: 0.5, 1, missing; 0.5, 2, missing; 0.5, 1, black; 0.5, 1, white; 0, 1, white; 0, 1, missing. The colour is read from the screen in a local session, at the middle of each square, as three numbers from 0 to 255 whose largest is recorded. Keep no picture. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| square | int | none | Which of the six |
| glow_colour | float | none | Of the material, alike in all channels |
| multiplier | float | none | Of the material |
| glow_texture | enum | none | missing, black or white |
| brightness | int | none | From 0 to 255 |

## Expected

The squares 1, 2 and 4 are brighter than 10, and 2 is brighter than 1. The squares 3, 5 and 6 are at most 2.

## Proved wrong by

One of the squares 3, 5 and 6 is brighter than 10, or one of the squares 1, 2 and 4 is at most 2.

## Result

Not run yet.
