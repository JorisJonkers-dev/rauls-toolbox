---
id: climate-timing-unit
spec: weather/weather-climate-and-day
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: the unit of the times of a climate

## Question

In which range are the four times of a climate, and in which steps?

## Hypothesis

Each is a number of steps of ten minutes since midnight, so none is above 144, and the four rise in their order.

## Tried above

- rung 1: the page of CLMT at fopdoc says one byte for each and gives no unit. The page of SetClimateTraitNumeric counts in minutes, and its example of 1050 is half past five in the afternoon.

## Inputs

Every climate in the player's own `FalloutNV.esm`, `Fallout3.esm` and their add-ons, read as data with the project's reader of plugins. Take the first four bytes of TNAM. Then take the volatility and the last byte, which `moon-phase-rule` needs. Write down no text of a record.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| climate | id | none | The climate |
| sunrise_begin | int | none | The first byte |
| sunrise_end | int | none | The second byte |
| sunset_begin | int | none | The third byte |
| sunset_end | int | none | The fourth byte |
| volatility | int | none | The fifth byte |
| moons | int | none | The sixth byte |

## Expected

No time above 144. For most climates the sunrise lies between 30 and 48, which is five to eight in the morning, and the sunset between 100 and 126.

## Proved wrong by

A time above 144, or four times that with steps of ten minutes give a sunrise in the afternoon.

## Result

Not run yet.
