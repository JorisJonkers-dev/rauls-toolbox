---
id: nif-solid-mesh-scale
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

# Observation: whether the scales in solid meshes do anything

## Question

Are there meshes whose scale is not 1, and are their points multiplied by it?

## Hypothesis

The scale of a search tree is always 1. That of a mesh is 1 nearly always, and otherwise it stretches the points.

## Tried above

- rung 1: the description has the fields and no word on what they do (spec C25, C27 and C35).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Count the scales in `bhkMoppBvTreeShape`, `bhkPackedNiTriStripsShape` and `bhkNiTriStripsShape` that are not 1 in any of their first three numbers, or in the only one. For those that are 10 percent or more away from 1, compare the sides of the box around the points with those of the box around what is drawn below the same node, with and without the scale. A side fits within 3 percent. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| trees | count | blocks | Search trees |
| trees_scaled | count | blocks | With another scale than 1 |
| meshes | count | blocks | Meshes of both kinds |
| meshes_scaled | count | blocks | With another scale than 1 |
| copy_differs | count | blocks | Packed meshes whose second scale is not the first |
| fits_with | count | blocks | Scaled ones that fit with the scale |
| fits_without | count | blocks | That fit without it |

## Expected

No tree and hardly any mesh is scaled, and those that are fit with the scale.

## Proved wrong by

Scaled trees or meshes that fit only the other way.

## Result

Not run yet.
