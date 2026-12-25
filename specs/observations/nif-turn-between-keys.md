---
id: nif-turn-between-keys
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

# Observation: how a turn runs between two keys

## Question

Does a turn between two keys go the shorter way at an even speed, for kinds 1 and 2 alike, and does kind 3 run on the curve of that kind (spec C30)?

## Hypothesis

Yes.

## Tried above

- rung 1: the description of the format says that keys of turns have no tangents (spec C24) and not how the game goes from one to the next (C30).
- rung 2: the files hold the keys and not what is between them.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN, whose function [GetNifBlockTranslation](https://geckwiki.com/index.php?title=GetNifBlockTranslation&oldid=40044) gives the position of a part of a loaded mesh in the world. No other mod. The mesh and its animation are made by code of this project, with names of its own; the mesh has an animation that a script command starts. A node turns about Z from 0 to 150 degrees in 3 seconds, with keys at both ends and one more at 1 second at 120 degrees. Its child, an empty node, is 100 units away from it along X. The two are there three times: with keys of kind 1, 2 and 3 (the three numbers 0). A fourth one has kind 1 and all four numbers of its last key with the other sign, which is the same turn. The mesh stands in the world without a turn. Read the places of both nodes and the time of the sequence in every frame, and work out the angle from the one to the other. Compare each frame with the curve at the time that was read in it, not at a time in the table below. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| node | enum | none | Which of the four |
| time | float | seconds | Time in the sequence |
| angle | float | degrees | The turn about Z |

## Expected

Kinds 1 and 2 are at 30 degrees after a quarter of a second, at 60 after half a second, at 90 after three quarters and at 135 after 2 seconds, and the fourth node does the same as the first. A turn whose speed is not even, because its four numbers go straight and are made one long afterwards, would be at 27.8 degrees after a quarter of a second and at 92.2 after three quarters of a second. Kind 3 is at 31.3, 69.8, 101.9 and 141.1 degrees. All within one degree.

## Proved wrong by

Kind 1 is not at an even speed, kind 2 is elsewhere than kind 1 between the keys, the fourth node goes round the long way, or kind 3 is elsewhere than on its curve.

## Result

Not run yet.
