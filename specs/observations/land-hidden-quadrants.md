---
id: land-hidden-quadrants
spec: records/cell-world-land
rung: 3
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

# Observation: which quarter each hide bit of a cell hides

## Question

Which quarter of the land is not drawn for each of the bits 0x1, 0x2, 0x4 and 0x8 of the flags of XCLC?

## Hypothesis

The bits follow the quarter numbers of the texture layers: 0x1 south-west, 0x2 south-east, 0x4 north-west, 0x8 north-east.

## Tried above

- rung 1: the page on the cell (https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html) numbers the quarters 1 to 4 and does not place them.
- rung 2: the data holds the bits and not what is drawn.

## Inputs

A plugin made for the test sets one bit in one exterior cell with flat land of one texture. Stand above the middle of the cell, look straight down with north at the top, and name the quarter in which the land is not drawn. Repeat for each bit.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| bit_1_quadrant | enum | quarter | Quarter hidden by 0x1: 0 south-west, 1 south-east, 2 north-west, 3 north-east, 4 none |
| bit_2_quadrant | enum | quarter | The same for 0x2 |
| bit_4_quadrant | enum | quarter | The same for 0x4 |
| bit_8_quadrant | enum | quarter | The same for 0x8 |

## Expected

0, 1, 2 and 3 in this order.

## Proved wrong by

Any other order, or a bit that hides nothing.

## Result

Not run yet.
