---
id: actor-ground-link-kinds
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

# Observation: the kinds of a connection, the marks without a name and the two lists of the map

## Question

Which numbers stand in the first field of a connection, what do the marks of a triangle beyond the six named ones go with, what is the list NVCA, and what do the lists of the record NAVI join?

## Hypothesis

The first field is 0 for a border between two cells, 1 for a way up, 2 for a way down and 3 for a mesh that can be switched off. NVCA lists the triangles with cover. The second list of NAVI names the meshes that can be reached over an ordinary border, those over preferred ground, and the doors.

## Tried above

- rung 1: the record pages leave all four without a name; for NVCA they guess triangle numbers.
- The names in the hypothesis are those of the layouts that this repository ships, which come from other projects.

## Inputs

The player's plugins of New Vegas and Fallout 3, read as data. For each connection: its first field, the difference in height between the two triangles, whether the two meshes are in different cells, and whether the other mesh is off from the start. For each bit of the marks of a triangle: how often it is set, and how often together with water, with a door, with a side that has no neighbour and with a place in NVCA. For each entry of the second list of NAVI: whether the mesh named is joined with the first by a connection, and whether the door named is in the list of doors of the mesh.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| kind | enum | none | First field of the connection |
| connections | count | none | Connections with that kind |
| height_step | float | units | Median of the height of the other triangle minus that of the own one |
| other_cell | count | none | Connections of that kind into another cell |
| bit | enum | none | Bit of the marks |
| bit_count | count | none | Triangles with that bit |
| bit_with_nvca | count | none | Triangles with that bit whose number is in NVCA |
| bit_with_water | count | none | Triangles with that bit and the mark for water |
| bit_with_door | count | none | Triangles with that bit and the mark for a door |
| bit_with_open_side | count | none | Triangles with that bit and a side without a neighbour |
| target_off | count | none | Connections of that kind to a mesh that is off from the start |
| map_joined | count | none | Entries of the lists of NAVI, by list, whose mesh is joined by a connection |
| map_doors | count | none | Doors in the last list that are doors of the mesh |

## Expected

Kind 1 goes up, kind 2 goes down, and all borders between cells whose two triangles lie at one height have kind 0. Meshes that are off from the start are reached by kind 3 alone. Nearly every triangle in NVCA has a side without a neighbour. All entries of the first two lists of NAVI are joined by a connection.

## Proved wrong by

A border between two exterior cells without a step in height and with another kind than 0, a kind 3 between two meshes of different cells, or an NVCA full of triangles inside the ground.

## Result

Not run yet.
