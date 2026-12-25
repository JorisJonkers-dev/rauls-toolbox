---
id: nif-solid-strips-unit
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

# Observation: the unit of a solid mesh of strips

## Question

Are the points of the meshes that a `bhkNiTriStripsShape` names in units of the plugin files, or in the unit of the other solid shapes?

## Hypothesis

In units of the plugin files.

## Tried above

- rung 1: the description says that the block of drawn meshes is used and gives no unit (spec C34).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take the bodies with such a shape, with a scale of 1, and with something drawn below their node. Divide the longest side of the box around what is drawn by that of the box around the points as the file has them. Count the results from 0.8 to 1.25 and those from 5.6 to 8.75. Record counts and the median only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| shapes | count | blocks | Shapes compared |
| as_drawn | count | blocks | Results near 1 |
| as_solid | count | blocks | Results near 7 |
| median_ratio | float | none | Median of the results |

## Expected

Nearly all are near 1.

## Proved wrong by

Most are near 7: then the reader has to multiply these points too. When there are no such shapes in the game, its mods and Fallout 3 are next.

## Result

Not run yet.
