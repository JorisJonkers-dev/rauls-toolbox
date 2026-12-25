---
id: nif-solid-triangle-side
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

# Observation: which side of a solid triangle is its front

## Question

Do the corners of a solid triangle go round in the direction of the drawn triangle on which it lies?

## Hypothesis

Yes.

## Tried above

- rung 1: the description does not say which side is the front (spec C37), nor how to go through the strips of a solid mesh (spec C36).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take the triangles of packed solid meshes to the root of the mesh, and the drawn triangles as well. Leave out what is drawn from both sides. A solid triangle lies on a drawn one when each of its corners has another corner of the drawn one within 0.2 units, and both are larger than 100 square units. For those, compare the directions that the order of the corners gives. Do the same, counted apart, for the solid meshes of strips, with every second triangle of a strip turned over. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| pairs | count | triangles | Solid triangles on a drawn one |
| same | count | triangles | With the same direction |
| opposite | count | triangles | With the opposite one |
| strip_pairs | count | triangles | Solid triangles of strips on a drawn one |
| strip_same | count | triangles | Of those, with the same direction |

## Expected

Nearly all have the same direction, those of strips too.

## Proved wrong by

About half of those of strips have the opposite one: then the direction does not change along a strip. Or most of the others have the opposite one, or both are about as frequent. In the second case the side does not matter to the game, or the files are of several tools.

## Result

Not run yet.
