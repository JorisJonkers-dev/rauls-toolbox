---
id: nif-solid-unit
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

# Observation: the unit of solid shapes

## Question

How many units of the plugin files is one unit of length in the blocks of a solid shape?

## Hypothesis

7.

## Tried above

- rung 1: no page that was read gives a unit (spec C11). Pages of two wikis refuse automated requests. A page on a later game is said to give 69.99125, so a tenth of it is measured beside 7.

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take the solid meshes of the kind `bhkPackedNiTriStripsShape` whose scale is 1 and whose body is a plain one. Multiply their points by a factor and take them through the nodes to the root of the mesh. Take the vertices of what is drawn in the same file to the root too. Use only points that are 2,000 units or more from the root with the factor 7: there 7 and 6.999125 are a quarter of a unit apart, and all other factors far more. For each of the factors 1, 6.999125, 7, 10 and 70 count the points with a drawn vertex within 0.1 units. For all solid meshes, however large, divide the longest side of the box around what is drawn by that of the box around the points as the file has them. Record counts and the median only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| points | count | points | Points far enough from the root |
| near_1 | count | points | With a drawn vertex near them, factor 1 |
| near_6_999125 | count | points | Factor 6.999125 |
| near_7 | count | points | Factor 7 |
| near_10 | count | points | Factor 10 |
| near_70 | count | points | Factor 70 |
| median_ratio | float | none | Median of the drawn side divided by the solid side |

## Expected

Factor 7 has by far the most near points, and the median is close to 7.

## Proved wrong by

Another factor has more. If 7 and 6.999125 have as many as each other, the points were too near to the root: take those above 4,000 units.

## Result

Not run yet.
