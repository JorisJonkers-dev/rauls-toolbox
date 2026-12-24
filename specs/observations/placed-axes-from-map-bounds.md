---
id: placed-axes-from-map-bounds
spec: records/placed-reference
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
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

# Observation: which way the X and Y axes of a worldspace point

## Question

Does the X of a cell grow to the east and its Y to the north?

## Hypothesis

Yes. In every worldspace with a map, the X of the north-west cell is smaller than that of the south-east cell, and its Y is greater.

## Tried above

- rung 1: the page on the worldspace record names the fields of the map bounds and does not say which way the numbers grow (specs/records/placed-reference.md C5).

## Inputs

Read the subrecord MNAM of every WRLD record in the New Vegas and Fallout 3 roots as data. By the page on the record it has 16 bytes: two 32-bit numbers for the usable size, then four signed 16-bit numbers, the X and Y of the north-west cell and the X and Y of the south-east cell. Count a record of another length apart and do not read it. Leave out records in which all four cell numbers are 0. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| worldspaces | count | records | WRLD records with map bounds that are not all 0, per game |
| x_grows_east | count | records | Records in which the X of the north-west cell is smaller |
| y_grows_north | count | records | Records in which the Y of the north-west cell is greater |
| x_equal | count | records | Records in which the two X are equal |
| y_equal | count | records | Records in which the two Y are equal |
| other_length | count | records | MNAM subrecords that are not 16 bytes long |

## Expected

`x_grows_east` and `x_equal` together give the number of worldspaces, and so do `y_grows_north` and `y_equal`. `x_equal` and `y_equal` are small, and `other_length` is 0.

## Proved wrong by

A worldspace in which the X of the north-west cell is greater or its Y is smaller. If all are like that on an axis, either the axis points the other way or the page has the names of the two cells the wrong way round. The data cannot tell these apart; then a request for the running game has to.

## Result

Not run yet.
