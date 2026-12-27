---
id: nif-surface-tangents
spec: nif/surfaces
rung: 2
status: refuted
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

Refuted: the two lists have changed places. Read on 27 December 2026 with `nvdata-nif`: every model of both games, loose and in archives. The two runs gave the same numbers. A vertex counts when both of its directions could be worked out from the triangles.

| root | list | vertices | close to first | first_opposite | second | second_opposite |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| New Vegas | first | 33,457,552 | 6,539 | 9,544 | 25,697,178 | 2,892,025 |
| New Vegas | second | 33,457,555 | 30,599,747 | 15,084 | 73,795 | 69,781 |
| Fallout 3 | first | 32,769,334 | 4,834 | 6,732 | 25,619,218 | 2,892,750 |
| Fallout 3 | second | 32,769,338 | 30,043,326 | 22,750 | 53,988 | 51,232 |

The first list points to where the second number grows in 77 and 78 of 100 vertices and the other way in 9, and the second list to where the first number grows in 91 and 92. The two are at right angles to the normal and to each other in 98 of 100 vertices, so where a texture is mirrored or askew on its mesh the lists do not follow it.
