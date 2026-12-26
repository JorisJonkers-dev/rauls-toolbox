---
id: nif-surface-tangents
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

# Observation: where the two directions of a vertex point

## Question

Does the first list of directions of a mesh follow the first number of the places in the texture?

## Hypothesis

Yes, and the second list follows the second number.

## Tried above

- rung 1: the description has the names of the two lists and not where they point (spec C20).

## Inputs

Read every mesh of each game as data and take the shapes with both lists and places in a texture. For each triangle whose places in the texture have an area, work out the direction in which the first number grows and the one in which the second number grows, and give both to its three corners. At each vertex add them up and bring them to length 1. Take the angles between each list and each of the two directions, and between each list and the opposite directions. An angle up to 20 degrees is close.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| root | enum | none | Which of the two games the files are from |
| list | enum | none | The first or the second list of the file |
| direction | enum | none | first, first_opposite, second or second_opposite: which way it is compared with |
| vertices | count | vertices | Vertices compared |
| close | count | vertices | Those with an angle up to 20 degrees |

## Expected

In each root `close` is more than nine tenths of `vertices` for the first list with `first` and for the second list with `second`.

## Proved wrong by

In a root another direction has more than half of the vertices of a list.

## Result

Not run yet.
