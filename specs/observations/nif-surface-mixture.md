---
id: nif-surface-mixture
spec: nif/surfaces
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: how thick a shape is that one sees through

## Question

Which number does a screen show for a shape that is mixed with what is behind it, and for one that is added to it?

## Hypothesis

The numbers of the screen are mixed and added, and not the light that they stand for. White with an alpha of a tenth over black is a tenth of white, and two that are added are the sum of both.

## Tried above

- rung 1: no page says in what the colours are mixed (spec C32).
- rung 2: the files have the two factors and not what they are multiplied with.

## Inputs

The original with the script extender. No other mod. The mesh is made by code of this project, with names and textures of its own, and a plugin of the project places it, without a turn, in the middle of an empty room of its own, 200 units before the camera and square to it. The room has no light and no fog, and its image space changes nothing. The mesh is a wall of three plain fields that no light changes: black, a grey of 128, and white. Before each field stand eight squares of 10 units without a light, all white. Three mix with the factors 6 and 7 and have the alpha 26, 128 and 230. Three are added with the factors 6 and 0 and have the same alphas. The last two are two layers each, one behind the other, with the alpha 26: one is mixed and one is added. The colour is read from the screen in a local session, at the middle of each square and beside it, as three numbers from 0 to 255 whose largest is recorded. Keep no picture. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| behind | int | none | The number of the field beside the square, from 0 to 255 |
| is_added | bool | none | The factors 6 and 0 |
| alpha | int | none | Of the square, from 0 to 255 |
| layers | int | none | One or two |
| brightness | int | none | From 0 to 255 |

## Expected

With `a` for the alpha divided by 255, every mixed square is `behind + (255 - behind) * a` for each of its layers, and every added one is `behind + 255 * a` for each, and at most 255. All within 3.

## Proved wrong by

Over black, the mixed square with the alpha 26 is brighter than 60, or the added one is.

## Result

Not run yet.
