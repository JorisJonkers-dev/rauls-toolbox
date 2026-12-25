---
id: nif-solid-packed-points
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

# Observation: whether solid meshes have points in a shorter form

## Question

Does any mesh of New Vegas or Fallout 3 have the byte set that says that its points take 16 bits a number?

## Hypothesis

No.

## Tried above

- rung 1: the description has the byte, says that the numbers have 16 bits, and doubts that they are the usual ones of that size (spec C32).

## Inputs

Read every mesh with the extension nif of the New Vegas root as data, loose or in an archive. Copies that are the same byte for byte count once. Do the same for the Fallout 3 root. Count the packed meshes with that byte set. For those, take the 16 bits as a usual number of that size (one bit of sign, five of exponent, ten of fraction), and as a whole number divided by 1,000; multiply by 7; and compare the longest side of the box around the points with that of what is drawn below the same node. A side fits within a tenth. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| meshes | count | blocks | Packed meshes |
| short | count | blocks | With the byte set |
| fits_usual | count | blocks | That fit as usual numbers of 16 bits |
| fits_whole | count | blocks | That fit as whole numbers |

## Expected

short is 0.

## Proved wrong by

It is not 0. Then the other two values say how to read them, and the reader takes them.

## Result

Not run yet.
