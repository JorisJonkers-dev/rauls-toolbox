---
id: nif-solid-shell
spec: nif/solid-shapes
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

# Observation: whether the skin of a solid shape makes it larger

## Question

Does a body rest on the numbers of a box or on its skin?

## Hypothesis

On its skin: the skin lies outside.

## Tried above

- rung 1: the description says that the skin serves as the surface, and not whether the numbers have it in them (spec C14).
- rung 2: skins in the files are 0.35 to 0.7 units, less than what a modeller leaves between a wall and its solid shape.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN. No other mod. The mesh is made by code of this project, with names of its own, and a plugin of the project places it, without a turn, on the flat floor of an empty room of its own. All bodies are on layer 1, fixed and without a weight. It has four nodes, 600 units apart. The first and the second hold a box with the half lengths 20, 20 and 10 in the numbers of the file, the third and the fourth a hull of the same eight corners. Their middles are 140 units above the floor. The hulls have their six planes. The radius is 0.05 on the first and the third and 4 on the others. For each: move the player to 400 units above its middle, wait three seconds, and read his height with GetPos, seen from the root of the mesh. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| shape | enum | none | Which of the four |
| height | float | units | Height of the player above the root |
| difference_box | float | units | Second minus first |
| difference_hull | float | units | Fourth minus third |

## Expected

Both differences are close to 27.65 units, 3.95 times 7.

## Proved wrong by

A difference is close to 0: the numbers have the skin in them already.

## Result

Not run yet.
