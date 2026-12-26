---
id: nif-surface-billboard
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

# Observation: which side of a billboard is its front

## Question

Which axis of a billboard node points to the camera?

## Hypothesis

Its positive Z axis when it turns in all directions, its negative Y axis when it turns about one.

## Tried above

- rung 1: the description says how each number turns and not which side is the front (spec C46).
- rung 2: the files have the numbers, and most of what hangs below them is flat and may be seen from both sides.

## Inputs

The original with the script extender. No other mod. The mesh is made by code of this project, with names and textures of its own. It has six billboard nodes in a row, 300 units apart, for the numbers 0, 1, 2, 3, 4 and 5, and one node of the other kind with its first bit set. Below each is a cube of 60 units whose six sides have six plain colours of their own, one for each axis and direction. A plugin of the project places the mesh without a turn on the floor of an empty room with a white light from all sides. The camera looks at each cube from 200 units away: from positive X, from negative Y, and from above at 60 degrees. Read from the screen in a local session which colour the side at the middle of the cube has, and keep no picture. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| node | enum | none | The number of the node, or world for the other kind |
| camera | enum | none | x, minus_y or above: where the camera is |
| front | enum | none | x, minus_x, y, minus_y, z or minus_z: the side of the cube at its middle |

## Expected

For the nodes 0, 2, 3 and 4 `front` is z from all three places. For 1, 5 and world it is minus_y from x and from minus_y.

## Proved wrong by

For a node `front` is another side than that from x or from minus_y.

## Result

Not run yet.
