---
id: nif-track-without-value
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

# Observation: what a track does outside its keys and without a value

## Question

Where does a node go before the first key, after the last key, and when its track has neither keys nor a value for the move?

## Hypothesis

It stays at the value of the first key, at that of the last key, and where the mesh has it.

## Tried above

- rung 1: the description of the format gives the number that stands for no value (spec C20) and nothing on what happens then (C21) or outside the keys (C25).
- rung 2: the files hold the keys, not what the game makes of them.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN, whose function [GetNifBlockTranslation](https://geckwiki.com/index.php?title=GetNifBlockTranslation&oldid=40044) gives the position of a part of a loaded mesh in the world. No other mod. The mesh and its animation are made by code of this project, with names of its own; the mesh has an animation that a script command starts. Three nodes stand 50 units from the origin. The sequence runs once from 0 to 4 seconds and does not repeat. The mesh stands in the world without a turn. Node A has keys for the move at 1 and 2 seconds that take it from 60 to 90 along X. Node B has a track with keys for the turn only and the number for no value as its move. Node C has a track whose move is not set and that has no keys at all. Read the place of each node and of the root of the mesh, and the time of the sequence, in every frame; the numbers below are the place of the node less that of the root. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| node | enum | none | A, B or C |
| time | float | seconds | Time in the sequence |
| x | float | units | Along X, from the origin of the mesh |
| y | float | units | Along Y |
| z | float | units | Along Z |

## Expected

A is at 60 until 1 second and at 90 from 2 seconds on. B and C stay where the mesh has them.

## Proved wrong by

A moves before 1 or after 2 seconds, or B or C leaves its place.

## Result

Not run yet.
