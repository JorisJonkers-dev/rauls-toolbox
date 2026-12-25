---
id: nif-solid-place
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

# Observation: where a solid shape hangs

## Question

Do the shapes of a body go through the place and the scale of the node that names it, and of all nodes above that one?

## Hypothesis

Yes, through all of them.

## Tried above

- rung 1: the description says which node a body belongs to and not in which space its numbers are (spec C10).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take the bodies on a node that is 100 units or more from the root of the mesh, or that has with all above it a scale below 0.8 or above 1.25, and that has something drawn below it. Work out the middle and the longest side of the box around the solid shapes, seen from the root, in three ways: through all nodes with their scales; through all nodes without the scales; and without any node. Compare with the box around what is drawn below the same node. Count a middle within 20 units, and a side within a tenth. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| far_bodies | count | bodies | Bodies on a node far from the root |
| far_full | count | bodies | Middle fits, all nodes |
| far_none | count | bodies | Middle fits, no node |
| scaled_bodies | count | bodies | Bodies on a scaled node |
| scaled_full | count | bodies | Side fits with the scale |
| scaled_without | count | bodies | Side fits without it |

## Expected

Most far bodies fit through all nodes and nearly none without. Most scaled ones fit with the scale.

## Proved wrong by

Most far bodies fit without the nodes, or most scaled ones without the scale. With fewer than 20 scaled bodies the second half stays open and needs a mesh of our own on rung 3.

## Result

Not run yet.
