---
id: nif-skin-vertex-place
spec: nif/skins-and-animations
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

# Observation: where a skin puts a vertex

## Question

Does a skinned vertex go through the transform of each of its bones and then through the place of that bone, with the results added by weight?

## Hypothesis

Yes. In the pose of the file itself, where the bones stand as they were bound, this gives the same place as the way of the shape through the nodes above it.

## Tried above

- rung 1: PyFFI says what a tool stores when it binds a shape (spec C5). No page says what the game computes (C6).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Take the shapes with a skin whose bones are all in the file. For each vertex with weights, work out its place as the hypothesis says, with the bones where the file has them, and its place through the shape and the nodes above it. Take the distance between the two. Work out the first place a second time with the transform of the whole skin put in front. Record counts and distances only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| shapes | count | shapes | Shapes compared |
| close | count | shapes | Shapes whose vertices are within 0.1 units |
| close_with_whole | count | shapes | The same with the transform of the whole skin |
| median_distance | float | units | Median distance of the first way |
| weight_sum_low | float | none | Smallest sum of the weights of a vertex |
| weight_sum_high | float | none | Largest sum |

## Expected

Most shapes are close. In those that are not, the file has the bones in another pose than the one in which they were bound, so all vertices of one bone are off together.

## Proved wrong by

Most shapes are off in the first way and close in the second. Whether the place of the shape itself matters in the game needs a second request on rung 3.

## Result

Not run yet.
