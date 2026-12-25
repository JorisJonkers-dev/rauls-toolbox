---
id: land-neighbour-edges
spec: records/cell-world-land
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

# Observation: whether neighbouring land meets when read as the pages on Oblivion say

## Question

Read as claims C9 to C12 of the spec say, do the heights of two neighbouring cells of New Vegas agree along their shared edge?

## Hypothesis

Yes: the bytes are signed, rows run along X and start at the smallest Y, and nearly every shared edge agrees in every point.

## Tried above

- rung 1: the page on New Vegas (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html) calls the bytes unsigned and gives no order; only the page on Oblivion does.

## Inputs

Read XCLC and VHGT of every exterior cell with land of the New Vegas root as data. For every pair of cells that are neighbours on the grid of one worldspace, compare the 33 heights of the shared edge: with signed bytes and with unsigned bytes, and each with rows along X and along Y. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| edges | count | edges | Pairs of neighbouring cells with land |
| signed_rows_x | count | edges | Edges that agree in all 33 points, signed bytes, rows along X from the smallest Y |
| signed_rows_y | count | edges | The same with rows along Y |
| unsigned_rows_x | count | edges | Unsigned bytes, rows along X |
| unsigned_rows_y | count | edges | Unsigned bytes, rows along Y |

## Expected

`signed_rows_x` is above 9 in 10 of `edges`, and the three others are far smaller.

## Proved wrong by

Another of the four readings agreeing on more edges, or none agreeing on most.

## Result

Not run yet.
