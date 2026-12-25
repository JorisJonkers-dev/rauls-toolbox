---
id: nif-angle-order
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

# Observation: the order and the sense of turns in an animation

## Question

In which order does the game apply the three angles of kind 4, and which way do the four numbers of a turn go?

## Hypothesis

About X first, then Y, then Z, each about an axis that stands still and counter-clockwise seen from its tip. The four numbers (cos, 0, 0, sin) of half an angle do the same as that angle about Z.

## Tried above

- rung 1: a page on an earlier version of the engine library lists nine orders and does not say which one counts here (spec C31). No page says how the four numbers belong to a node's nine (C32).
- rung 2: the files hold the numbers and not the pose.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN, whose function [GetNifBlockTranslation](https://geckwiki.com/index.php?title=GetNifBlockTranslation&oldid=40044) gives the position of a part of a loaded mesh in the world. No other mod. The mesh and its animation are made by code of this project, with names of its own; the mesh has an animation that a script command starts. Six nodes each have two empty nodes 100 units away along X and Y. Their tracks hold one turn each: 30 degrees about X, about Y and about Z as angles, all three together (30, 50 and 70 degrees) as angles, 30 degrees about Z as four numbers, and 30 degrees about Z written into the node itself with no track. Read the places of the empty nodes one second after the start. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| node | enum | none | Which of the six |
| empty | enum | none | The empty node along X or Y |
| x | float | units | Along X, from its parent |
| y | float | units | Along Y |
| z | float | units | Along Z |

## Expected

The node with all three angles is where the order X, Y, Z puts it, and the last two and the one with the angle about Z agree.

## Proved wrong by

Another order fits, or one of the ways turns to the other side.

## Result

Not run yet.
