---
id: placed-rotation-order
spec: records/placed-reference
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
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

# Observation: the sign and the order of the three angles of a placed object

## Question

In which order, about which axes and in which direction does the game apply the three angles of a placed object?

## Hypothesis

About the fixed axes of the world, first Z, then Y, then X, each clockwise seen from the positive end of the axis.

## Tried above

- rung 1: pages of script functions give the direction of each angle for actors (specs/records/placed-reference.md C6 to C8). No page on Fallout 3 or New Vegas gives the order (C10).
- rung 2: the data files hold the angles, not what the game makes of them.

## Inputs

**Not before the unit is known.** The angles below are radians, which the request placed-rotation-unit checks in the data files. If it finds another unit, rewrite this request first.

The original with the script extender, the capture plugin of this project and JIP LN, whose function [GetNifBlockTranslation](https://geckwiki.com/index.php?title=GetNifBlockTranslation&oldid=40044) gives the position of a part of a loaded mesh in the world. No other mod.

A static mesh made by code of this project has three empty nodes of its own names, 100 units from the origin along +X, +Y and +Z. A test plugin made by code places it five times in one interior cell, far from each other. The angles are written in the file, in radians:

| Reference | About X | About Y | About Z |
| --- | --- | --- | --- |
| R0 | 0 | 0 | 0 |
| RX | 30 degrees | 0 | 0 |
| RY | 0 | 30 degrees | 0 |
| RZ | 0 | 0 | 30 degrees |
| R3 | 30 degrees | 50 degrees | 70 degrees |

Enter the cell, wait until it is loaded, and read the world position of the three nodes and of the reference itself, for every reference. Subtract the position of the reference. The calibration is R0: the three nodes must be at 100 along their own axis, or the readout is wrong.

RX, RY and RZ give the direction of each angle. Then find the order from R3. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| reference | enum | none | R0, RX, RY, RZ or R3 |
| node | enum | none | The node on +X, +Y or +Z |
| offset_x | float | units | X of the node minus X of the reference |
| offset_y | float | units | The same for Y |
| offset_z | float | units | The same for Z |

## Expected

| Reference | Node on +X | Node on +Y | Node on +Z |
| --- | --- | --- | --- |
| RX | 100, 0, 0 | 0, 86.6, -50 | 0, 50, 86.6 |
| RY | 86.6, 0, 50 | 0, 100, 0 | -50, 0, 86.6 |
| RZ | 86.6, -50, 0 | 50, 86.6, 0 | 0, 0, 100 |
| R3 | 22, -68.3, 69.7 | 60.4, 65.6, 45.2 | -76.6, 32.1, 55.7 |

All within 0.5.

## Proved wrong by

A value more than 0.5 away from the table. If RX, RY and RZ fit and R3 does not, the order is another one; the node on +Y tells which:

| Order about the fixed axes | Node on +Y of R3 |
| --- | --- |
| Z, Y, X | 60.4, 65.6, 45.2 |
| Z, X, Y | 73.5, 29.6, 61.0 |
| Y, Z, X | 94.0, 29.6, -17.1 |
| Y, X, Z | 81.4, 29.6, -50.0 |
| X, Z, Y | 90.6, 29.6, 30.2 |
| X, Y, Z | 94.5, -6.4, -32.1 |

Turning about the object's own axes in one order is the same as turning about the fixed axes in the opposite order, so the table covers both. If a sign differs in RX, RY or RZ, work the table out again with that sign before the order is read.

## Result

Not run yet.
