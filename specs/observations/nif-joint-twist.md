---
id: nif-joint-twist
spec: nif/joints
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

# Observation: to which side the twist of a joint grows

## Question

To which side can a limb turn about its own line when its ragdoll joint has a twist from 0 to 1.5?

## Hypothesis

The angle goes from the first body, which is the limb, to the second one, by the right-hand rule about the line. So the limb turns by the left-hand rule.

## Tried above

- rung 1: the description has two angles and no direction (spec C11).
- rung 2: [skeleton-joints](skeleton-joints.md) finds this direction out of range by 0.133 radians in the animations and the other one by 0.161, over 13 skeletons. That does not decide it.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN. No other mod. A creature of the project, whose skeleton and skin are made by code: a trunk of 40 kilograms on the floor of an empty room, and one arm straight out of it, level, with a weight that hangs beside its line on the right. The joint of the arm has a cone of 0.05, a plane from -0.05 to 0.05 and a twist from 0 to 1.5. A second one has the weight on the left. Kill both with Kill, and read the turn of the arm's bone after five seconds. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| side | enum | none | On which side the weight hangs |
| turned | float | radians | How far the arm has turned about its line |

## Expected

One of the two arms turns by more than one radian, and the other one stays.

## Proved wrong by

The arm that turns is the one that the hypothesis lets stay.

## Result

Not run yet.
