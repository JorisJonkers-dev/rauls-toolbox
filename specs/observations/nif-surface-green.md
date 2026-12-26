---
id: nif-surface-green
spec: nif/surfaces
rung: 2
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

# Observation: which way the green of a normal map goes

## Question

Does a slope that falls towards larger second numbers of the texture have a green above the middle or below it?

## Hypothesis

Above: green goes with the second number, as red goes with the first.

## Tried above

- rung 1: no page that was read says it for these games. One on the game before them refuses automated requests (spec C18).

## Inputs

Take every set of textures of each game, in meshes and in records, that has both a height map and a texture of directions of the same width and height. White is high. At each pixel that is not on an edge, take the slope of the height across and down from its neighbours. Leave out pixels where that slope is less than 2 of 255. A slope that falls to the right should have a red above 128, one that falls downwards a green above 128. Count both. The count of red says whether white is high: where it is below a half, the set is turned over, and its green is counted the other way round.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| root | enum | none | Which of the two games the files are from |
| channel | enum | none | red or green |
| sets | count | sets | Sets compared |
| pixels | count | pixels | Pixels compared for the channel |
| above | count | pixels | Those where the channel is above 128 as described |
| turned_over | count | sets | Sets in which black is high |

## Expected

In each root, `above` is more than two thirds of `pixels` for green.

## Proved wrong by

In a root, `above` is less than a third of `pixels` for green: green goes the other way. In between nothing is decided.

## Result

Not run yet.
