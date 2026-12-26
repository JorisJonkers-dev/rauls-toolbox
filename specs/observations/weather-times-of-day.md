---
id: weather-times-of-day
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

# Observation: how many times of the day a weather has

## Question

How many times of the day do the colours of a weather have in the plugins of New Vegas, in those of Fallout 3, and in both games in one?

## Hypothesis

A weather of New Vegas has six and one of Fallout 3 has four, always the same for the ten kinds of colour and for the clouds, and a weather with four has no modifier of the image space for noon and midnight.

## Tried above

- rung 1: the pages of the record at fopdoc give six times for one game and four for the other. They do not say whether a plugin can mix the two.

## Inputs

The player's own `FalloutNV.esm`, `Fallout3.esm` and their add-ons, and the plugins of both games in one where they are there, read as data with the project's reader of plugins. For every weather take the length of NAM0 and of PNAM and which of the six modifiers it has. Count the weathers for each combination. Write down no text of a record.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| plugin | id | none | The plugin |
| colour_bytes | int | bytes | The length of NAM0 |
| cloud_bytes | int | bytes | The length of PNAM |
| modifiers | int | none | Which of the six are there, as bits from 1 to 32 |
| weathers | count | records | How many have this combination |

## Expected

In New Vegas 240 bytes and 96 bytes, in Fallout 3 160 and 64, and in Fallout 3 no modifier with the bits 16 and 32. In both games in one both lengths occur.

## Proved wrong by

A third length, a weather whose two lengths stand for different numbers of times, or a modifier for noon in a weather with four times.

## Result

Not run yet.
