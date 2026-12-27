---
id: nif-surface-green
spec: nif/surfaces
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-26
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: count-of-surfaces-2026-12-27
runs: 2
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

Supported. Read on 27 December 2026 with `nvdata-nif` and `nvdata-dds`: every model of both games, loose and in archives, the sets of textures in meshes alone and none of a record. The two runs gave the same numbers.

| root | sets | channel | pixels | above | turned_over |
| --- | ---: | --- | ---: | ---: | ---: |
| New Vegas | 13 | red | 1,274,093 | 945,733 (74 %) | 0 |
| New Vegas | 13 | green | 1,548,347 | 1,174,052 (76 %) | |
| Fallout 3 | 12 | red | 1,706,897 | 1,393,146 (82 %) | 0 |
| Fallout 3 | 12 | green | 2,069,391 | 1,715,047 (83 %) | |

Those are few sets, so every texture of directions of a part with the flag for specular light was looked at a second time without a height map. The slopes of one surface fit together: how the slope across changes from row to row is how the slope down changes from column to column. For each texture that is a number from -1 to 1, above 0 when green goes with the second number and below 0 when it goes the other way. It was above 0.1 in 2,043 textures of New Vegas and 1,495 of Fallout 3, below -0.1 in 374 and 68, and in between in 467 and 267. So a few textures of the games are made for the other rule, more of them in New Vegas, and nothing in a file marks them.
