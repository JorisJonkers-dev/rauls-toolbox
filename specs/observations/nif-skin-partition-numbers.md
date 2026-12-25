---
id: nif-skin-partition-numbers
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

# Observation: what the numbers in the partitions of a skin count

## Question

Do the corners of a partition count its own vertices, and does the list of body parts have one entry for each partition, in the same order?

## Hypothesis

Yes to both.

## Tried above

- rung 1: the description of the format has the fields and not what the corners count (spec C9), and does not say how the two lists belong together (C12).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. For each partition compare its largest corner with its own number of vertices and with that of the shape. Turn its triangles into numbers of the shape and compare them with the triangles of the shape, as sets. Compare the length of the list of body parts with the number of partitions. For each entry take the names of the bones of the partition with that number, sort them by side and limb, and count how often side and limb are those of the body part. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| partitions | count | partitions | Partitions read |
| corners_inside | count | partitions | Largest corner below the partition's own number of vertices |
| same_triangles | count | shapes | Shapes whose partitions have together the triangles of the shape |
| equal_lengths | count | shapes | Shapes with as many entries as partitions |
| limb_fits | count | partitions | Partitions of a limb whose bones are of the limb of their entry |
| limb_differs | count | partitions | Those whose bones are of another limb |
| bone_byte_outside | count | bytes | Bytes of a weight of 0 that are at or above the number of bones of the partition |
| weights_only_here | count | shapes | Shapes whose weights are in the partitions and not in the skin's data |
| weights_per_vertex | count | partitions | Partitions per number of weights per vertex |

## Expected

All corners are inside, all lists are equally long, and nearly all limbs fit.

## Proved wrong by

Partitions with a corner outside, or lists of different length, or limbs that fit no better than by chance.

## Result

Not run yet.
