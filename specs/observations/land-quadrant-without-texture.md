---
id: land-quadrant-without-texture
spec: records/cell-world-land
rung: 3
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

# Observation: what a quarter without a base texture is drawn with

## Question

With which texture is a quarter drawn that has no BTXT, and one whose BTXT names no texture?

## Hypothesis

Both with the default land texture that the ini file of the game names.

## Tried above

- rung 1: the page on the record (https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html) allows a form id of none and does not say what is drawn.
- rung 2: the data does not say what is drawn.

## Inputs

A plugin made for the test has one exterior cell with flat land: one quarter without BTXT, one with a BTXT of none, one with a texture of the test's own. Look at each from above, then change the ini setting of the default land texture to the test's texture and look again.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| missing_follows_ini | bool | none | The quarter without BTXT shows the texture the setting names |
| none_follows_ini | bool | none | The quarter with a BTXT of none does too |

## Expected

Both true.

## Proved wrong by

A quarter that does not change with the setting.

## Result

Not run yet.
