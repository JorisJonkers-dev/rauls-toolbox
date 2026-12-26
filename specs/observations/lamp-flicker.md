---
id: lamp-flicker
spec: light/rooms-and-lamps
rung: 3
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

# Observation: how a lamp flickers and pulses

## Question

How does the brightness of a lamp change over time for each of its marks?

## Hypothesis

A pulsing lamp follows a wave that repeats, a flickering one has no pattern that repeats, and the slow marks do the same at a lower speed. The colour does not change, unless one of the marks for a shifting colour is set.

## Tried above

- rung 1: the pages of the record and of GetLightFlag give the names of the marks and no numbers.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender and, for New Vegas, JIP LN and JohnnyGuitar NVSE. A plugin of this project's own with one room: a box of flat grey surfaces, made by code, without a sound, a person or anything else in it. The room is black, with one white lamp and one white card at half its radius. Read the brightness and the colour of the card in every frame for ten seconds, with each of the marks 3, 6, 7, 8, 11 and 12 alone, which SetLightFlag sets, and once without a mark. For Fallout 3 the plugin has a lamp for each mark. Repeat each with a second lamp of the same record in another corner, to see whether both change together, and once more after a load of the same save. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of the surface. The picture stays private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| mark | int | none | The number of the mark, -1 for none |
| time | duration | milliseconds | Since the first frame |
| brightness | float | share of full | The card against the same card without a mark |
| red | float | share of white | Red of the card |
| green | float | share of white | Green of the card |
| blue | float | share of white | Blue of the card |
| length_of_a_wave | duration | milliseconds | For the pulsing marks |
| changes_together | bool | none | Whether two lamps of one record have the same brightness in every frame |

## Expected

The marks 7 and 8 give a wave with a fixed length, longer for 8. The marks 3 and 6 give changes without a fixed length, fewer in a second for 6. The brightness never goes above that without a mark.

## Proved wrong by

A pulse without a fixed length, a flicker that repeats within ten seconds, or a slow mark that is as fast as the other.

## Result

Not run yet.
