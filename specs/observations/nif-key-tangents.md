---
id: nif-key-tangents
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

# Observation: which tangent of a key is which, and its unit

## Question

Is the first stored tangent of a key of kind 2 the one of the piece after the key, and is it a change over the whole piece?

## Hypothesis

Yes: the forward tangent, which comes first in the file, belongs to the piece after the key, and it is the slope of the curve times the length of that piece.

## Tried above

- rung 1: the description of the format names the two and says neither (spec C27).

## Inputs

Read every animation file with the extension kf of the New Vegas root as data. Copies that are the same byte for byte count once. Take the groups of keys of kind 2 with at least three keys. At each key that has neighbours at uneven times, by a factor of 1.5 or more, take the first and the second tangent. A smooth curve has one speed at the key, so of the four readings (first or second tangent is the one ahead; a tangent is per piece or per second) the right one makes the speeds before and after the key equal. Count for each reading how many keys fit within 2 percent. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| keys | count | keys | Keys compared |
| equal_tangents | count | keys | Keys whose two tangents are the same number |
| first_ahead_per_piece | count | keys | Keys that fit the hypothesis |
| second_ahead_per_piece | count | keys | Keys that fit with the two exchanged |
| per_second | count | keys | Keys whose tangents are equal without any correction |

## Expected

Most keys fit the first reading.

## Proved wrong by

Most keys fit one of the others.

## Result

Not run yet.
