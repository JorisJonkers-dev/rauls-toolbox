---
id: land-normal-encoding
spec: records/cell-world-land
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

# Observation: how a byte of a land normal stands for a direction

## Question

Is a byte of VNML a signed number, or an unsigned one whose middle means zero?

## Hypothesis

It is unsigned with the middle of its range as zero: 127 or 128 means zero, 255 the positive end.

## Tried above

- rung 1: the page on the record (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html) gives three unsigned bytes and no scale; the page on Oblivion gives no scale either.

## Inputs

Read VNML and VHGT of every LAND record of the New Vegas root as data. For each point that is not on an edge of its cell, take the slope of the heights around it, built as claims C9 to C11 of the spec say, and the direction that stands straight on it. Decode the three bytes both ways, as a signed number and as an unsigned one minus 127.5, and take the angle between each and that direction. Record counts and the middle angles only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| points | count | points | Points compared |
| signed_close | count | points | Points where the signed reading is within 15 degrees |
| offset_close | count | points | Points where the offset reading is within 15 degrees |
| signed_angle | float | degrees | Median angle of the signed reading |
| offset_angle | float | degrees | Median angle of the offset reading |
| z_min | int | none | Smallest third byte, unsigned |

## Expected

`offset_close` is near `points`, `signed_close` is small, and `z_min` is above 127.

## Proved wrong by

The signed reading being the closer one, or neither reading being within 15 degrees for most points.

## Result

Not run yet.
