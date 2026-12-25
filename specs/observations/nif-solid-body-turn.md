---
id: nif-solid-body-turn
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

# Observation: which way a body is turned

## Question

Which way do the four numbers of the turn of a `bhkRigidBodyT` go?

## Hypothesis

Counter-clockwise about (x, y, z), seen from its tip.

## Tried above

- rung 1: the description names the four fields and not the way they turn (spec C6).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take the bodies of this kind with a turn and with something drawn below their node. The angle has to lie between 20 and 70 degrees or between 110 and 160: a quarter turn gives the same box both ways. The shape has to be more than twice as long along one of its axes as along the others. Take the solid shapes to the space of the node, once with the turn and once with the opposite one, and compare the three sides of the box around them with those of the box around what is drawn below the node. A side fits within a tenth. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| bodies | count | bodies | Bodies compared |
| fits | count | bodies | All three sides fit with the turn |
| fits_opposite | count | bodies | All three fit with the opposite turn |
| length_off | count | bodies | Turns whose four numbers do not have the length 1 to within a hundredth |

## Expected

Nearly all bodies that fit one way fit the first, and no length is off.

## Proved wrong by

Most fit the opposite turn.

## Result

Not run yet.
