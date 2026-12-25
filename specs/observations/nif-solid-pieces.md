---
id: nif-solid-pieces
spec: nif/solid-shapes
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

# Observation: how the pieces of a packed mesh divide it

## Question

Do the pieces of a packed mesh have its points one after the other, and does any triangle lie in two of them?

## Hypothesis

The points of all pieces together are the points of the mesh, and no triangle lies in two.

## Tried above

- rung 1: the description gives the number of points of a piece and no first point (spec C30), and does not say whether its filter or that of the body counts (C31).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take every `hkPackedNiTriStripsData`. Add up the points of its pieces and compare the sum with the number of points. Give each piece the points that follow those of the piece before it, and count the triangles with corners in two pieces and those with a corner in none. Count the pieces whose layer is not that of the body. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| meshes | count | blocks | Packed meshes |
| several | count | blocks | With two pieces or more |
| sum_differs | count | blocks | Whose sum is not the number of points |
| triangles | count | triangles | Triangles of those with several pieces |
| crossing | count | triangles | With corners in two pieces |
| outside | count | triangles | With a corner in none |
| other_layer | count | pieces | Pieces with another layer than their body |

## Expected

No sum differs, and no triangle crosses or lies outside.

## Proved wrong by

Meshes with several pieces whose triangles cross: the pieces divide the points in another way. When many pieces have another layer than their body, a request on rung 3 has to ask which one counts.

## Result

Not run yet.
