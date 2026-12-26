---
id: nif-surface-texture-move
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

# Observation: how a texture moves

## Question

Which way does a texture move that a controller changes, about which point does it grow, and how does the time go?

## Hypothesis

The move is added to the place in the texture; the scale has its middle at 0.5; the time is that of the game times the frequency plus the phase.

## Tried above

- rung 1: the description has the names of the five changes and of the times only (spec C42 and C43).
- rung 2: the files have the numbers and not which way the texture goes.

## Inputs

The original with the script extender. No other mod. The mesh is made by code of this project, with names and textures of its own, and a plugin of the project places it, without a turn, in the middle of an empty room of its own, 200 units before the camera and square to it. The mesh has five squares of 100 units side by side. The places in the texture go from 0 at the left and at the top to 1 at the right and at the bottom. The texture is black with one white line of 2 pixels of 256 across it, at a quarter from the left. A controller changes each square, as the columns say, with a straight curve from 0 seconds to 8 seconds that begins again: a move across from 0 to 1 with the frequency 1 and the phase 0; the same with the frequency 2; the same with the phase 2; a scale across from 1 to 2; a turn from 0 to 1.5. Stop the time of the game 1 second and 3 seconds after the start, by its own counter of seconds. Read from the screen in a local session where the line crosses the middle row of each square, from 0 at the left to 1 at the right, and keep no picture. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| square | int | none | Which of the five |
| change | enum | none | move, scale or turn |
| frequency | float | none | Of the controller |
| phase | float | none | Of the controller |
| second | int | seconds | When it was read: 1 or 3 |
| line | float | none | Where the line is, from 0 to 1; -1 when it is not seen |

## Expected

Between second 1 and second 3 the line of the first square goes to the left by 0.25, that of the second by 0.5, and that of the third by 0.25. At second 1 the line of the third square is 0.25 to the left of that of the first, or 0.75 to the right. The line of the fourth goes towards 0.5.

## Proved wrong by

The line of the first square goes to the right, or the second is as fast as the first, or the third is at the same place as the first at second 1, or the line of the fourth square goes away from 0.5.

## Result

Not run yet.
