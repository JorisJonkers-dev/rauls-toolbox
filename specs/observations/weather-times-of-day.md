---
id: weather-times-of-day
spec: weather/weather-climate-and-day
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none, and Tale of Two Wastelands in the third run
scenario: none
capture: count-of-weathers-2026-12-27
runs: 3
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

Supported in the lengths, and proved wrong in that every weather of New Vegas has six times.

Fallout 3 and its add-ons have 45 weathers with 160 and 64 bytes, so with four times. None has a modifier for noon or midnight.

New Vegas and its add-ons have 98: 90 with 240 and 96 bytes, and 8 with 160 and 64. Six times are there in every weather of the main plugin. Of the 90, 27 have all modifiers but that for midnight, 26 have all six and 17 the first four.

Many of the 90 leave a time out, although its colours are there. The light around at midnight is black in 67, the one of the night in 14 and another one in 9. At noon it is black in 29.

With Tale of Two Wastelands, which plays both games as one, there are 109, all with 240 and 96 bytes. The light around at midnight is black in 42, the one of the night in 58 and another one in 9. In 29 of the 42 every other colour at midnight is black too, but that of the horizon, which is one and the same in nearly all of them. At noon the light around is black in 6, and in 4 of these by day too.

What the game shows at a time that is left out is not part of this. It is asked in light-of-a-weather.
