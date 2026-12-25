---
id: nif-key-curve-ends
spec: nif/skins-and-animations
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

# Observation: the curve of kind 3 at uneven times and at its ends

## Question

How does the game correct the tangents of keys of kind 3 for uneven times, and what are they at the first and the last key?

## Hypothesis

The speed is the same before and after a key, and at an end the missing piece counts as one like its neighbour.

## Tried above

- rung 1: pages on this curve give the formula for even times and say that a correction is meant (spec C28). None says what this engine does (C29).
- rung 2: the files hold the three numbers and not the curve.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN, whose function [GetNifBlockTranslation](https://geckwiki.com/index.php?title=GetNifBlockTranslation&oldid=40044) gives the position of a part of a loaded mesh in the world. No other mod. The mesh and its animation are made by code of this project, with names of its own; the mesh has an animation that a script command starts. One node moves along X with three keys of kind 3 at 0, 1 and 4 seconds, at 0, 30 and 0 units, with tension, bias and continuity 0. A second one has the same keys with tension 0.5, a third with bias 0.5, a fourth with continuity 0.5. Read the place of each in every frame. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| node | enum | none | Which of the four |
| time | float | seconds | Time in the sequence |
| x | float | units | Along X, from the origin of the mesh |

## Expected

The first node has the same speed just before and just after 1 second.

## Proved wrong by

Its speed jumps there, or its curve before 1 second is not the one of the hypothesis within 0.1 units.

## Result

Not run yet.
