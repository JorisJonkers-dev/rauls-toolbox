---
id: fog-curve
spec: weather/weather-climate-and-day
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: how thick the fog is at a distance

## Question

How much of the colour of the fog does a surface show at a distance, by the near distance, the far distance and the power of a room and of a weather? When do the numbers for the night count outside, does the sky have fog, and is the fog mixed in the numbers of the screen or as light?

## Hypothesis

The way between the near and the far distance as a share, raised to the power, and all of it from the far distance on. It goes by the distance from the camera and not by the depth in the picture. Outside the numbers for the day count from the morning to the evening. The sky has no fog. What is mixed is the number of the screen, in a room and outside.

## Tried above

- rung 1: the pages of the record (fopdoc, CELL and WTHR) name the distances and the power and give no meaning. The page of GetWeatherTraitNumeric gives them as the record has them.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender. A plugin of this project's own, made by code, with one room and one small worldspace and nothing in them but flat cards. In the room the light around is white, the fog is red, and ten white cards stand at a tenth, two tenths and so on up to the whole of the far distance of 7,000 units, none before another and three more at the same distance at the left edge, in the middle and at the right edge of the picture. Read them with a near distance of 0, of 1,400 and of minus 1,400, and with the powers 0.25, 0.5, 1 and 2. In the worldspace the same cards, a weather with a red fog for the day and a green one for the night with other distances and powers, and a sky that is blue at the horizon and above. Read the cards and the sky just above the horizon every ten minutes of the game from an hour before the end of the day to an hour after the beginning of the night. Last, a black card beside each white one, in the room and in the worldspace, in a grey fog of 128 with the power 1. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of a card. The picture stays private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| distance | float | units | From the camera to the card |
| near | float | units | The near distance of the fog |
| far | float | units | The far distance of the fog |
| power | float | none | The power of the fog |
| share | float | none | How much of the colour of the fog the card shows |
| share_at_the_edge | float | none | The same for the cards at the edges of the picture |
| hour | float | hours | The time of the game |
| number_of_black | int | of 255 | What a black card shows in the grey fog |
| sky_has_fog | bool | none | Whether the sky above the horizon has the colour of the fog |

## Expected

With the power 1 and a near distance of 0 the shares lie on a straight line from 0 to 1. With the power 0.5 the card at a fourth of the way shows a half. The cards at the edges show the same as the one in the middle. The sky stays blue. In the grey fog the black card at half of the way shows 64 and the white one 192, inside and outside.

## Proved wrong by

A straight line with another power than 1, a card at the far distance that still shows white, a card at an edge with another share than the one in the middle, a red sky at the horizon, or a black card at half of the way in the grey fog that shows about 93, which is what a mixture of light gives.

## Result

Not run yet.
