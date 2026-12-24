---
id: placed-rotation-unit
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

# Observation: whether the angles of a placed object are stored in radians

## Question

Are the three rotation values in the DATA subrecord of a placed object radians?

## Hypothesis

Yes. Nearly all values lie between -6.29 and 6.29, and quarter turns occur as 1.571, 3.142 and 4.712 far more often than their neighbours.

## Tried above

- rung 1: the page on the subrecord leaves the unit open (specs/records/placed-reference.md C11).

## Inputs

Read the DATA subrecord of every REFR, ACHR and ACRE record in the New Vegas and Fallout 3 roots as data. Take the fourth to the sixth float of each. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| references | count | records | Records read, per game and kind |
| not_24_bytes | count | records | Records whose DATA is not 24 bytes long |
| inside | count | values | Values that are not 0 and lie between -6.29 and 6.29 |
| outside | count | values | Values outside that range |
| quarter_turns | count | values | Values within 0.001 of 1.5708, 3.1416 or 4.7124, or their negatives |
| near_degrees | count | values | Values within 0.001 of 90, 180 or 270, or their negatives |

## Expected

Fewer than 1 in 1000 values lie outside. Quarter turns are at least 1 in 20 of the values that are not 0, and values near 90, 180 or 270 do not occur more often than chance.

## Proved wrong by

More than 1 in 1000 values outside the range, or more values near 90, 180 and 270 than quarter turns in radians.

## Result

Not run yet.
