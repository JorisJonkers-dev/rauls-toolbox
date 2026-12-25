---
id: nif-solid-hidden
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

# Observation: whether a hidden node is solid

## Question

Does a body stand on a box whose node the file says not to show?

## Hypothesis

Yes.

## Tried above

- rung 1: the description has no word on it (spec C38).
- rung 2: the files have the flag and not what it does.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN. No other mod. The mesh is made by code of this project, with names of its own, and a plugin of the project places it, without a turn, on the flat floor of an empty room of its own. All bodies are on layer 1, fixed and without a weight. It has three nodes, 600 units apart, each with a box with the half lengths 20, 20 and 10 in the numbers of the file, 140 units above the floor. The first is shown. The second has bit 0 of its flags set. The third hangs from a node that has it set. For each: move the player to 400 units above its middle, wait three seconds, and read his height with GetPos, seen from the root of the mesh. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| node | enum | none | Which of the three |
| height | float | units | Height of the player above the root |

## Expected

The same height on all three, some 210 units.

## Proved wrong by

The player is on the floor below the second or the third.

## Result

Not run yet.
