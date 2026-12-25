---
id: actor-ground-triangle-links
spec: world/ground-for-paths
rung: 2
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

# Observation: what the edge numbers of a triangle count, and where its corners lie

## Question

Is the edge number of a side the number of the neighbouring triangle, -1 where there is none, and a place in the list of connections when the side has the mark for another mesh? Are the corners places in the worldspace?

## Hypothesis

Yes to all three. The corners of a triangle go round against the clock when seen from above.

## Tried above

- rung 1: the record page names three edge numbers and three marks and does not say what they count, and gives the corners without an origin.

## Inputs

The player's plugins of New Vegas and Fallout 3, read as data. For every NAVM record: for each side of each triangle, look for the triangle that shares its two corners, and compare its number with the edge number. Count the sides without a neighbour by their edge number. Count the sides with a mark for another mesh whose edge number is below the number of connections. Count the marks 0x1, 0x2 and 0x4 apart, for each of the three sides. For exterior cells, count the corners inside the square of the cell in the worldspace. Count the triangles by the sign of their area seen from above.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | New Vegas or Fallout 3 |
| sides | count | none | Sides looked at |
| neighbour_agrees | count | none | Sides whose edge number is the neighbour |
| open_minus_one | count | none | Sides without a neighbour and with -1 |
| mark_on_side | count | none | Sides without a neighbour whose triangle has the mark, for each of the nine pairs of a mark and a side, in triangles with one such side |
| open_other | count | none | Sides without a neighbour, without a mark and with another number |
| external_in_range | count | none | Sides with a mark and a number below the number of connections |
| external_out_of_range | count | none | Sides with a mark and another number |
| corners_in_cell | count | none | Corners of exterior meshes inside the square of their cell in the worldspace |
| corners_outside | count | none | The other corners of exterior meshes |
| counter_clockwise | count | none | Triangles that go round against the clock from above |

## Expected

All sides with a neighbour agree, all open sides have -1, and no number of a marked side is out of range.

## Proved wrong by

More than some faulty meshes in which the neighbour and the edge number differ, or in which a mark goes with another side than its own.

## Result

Not run yet.
