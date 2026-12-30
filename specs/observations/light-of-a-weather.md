---
id: light-of-a-weather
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

# Observation: how the two lights of a weather are added

## Question

How does the brightness of a surface outside follow from its own colour, the light around and the light of the sun of a weather, and the angle at which the sun falls on it? And what does the image space of the worldspace change of it?

## Hypothesis

The number on the screen is the number of the surface multiplied by the light around plus the sunlight times the cosine of the angle between the surface and the sun, all three from 0 to 1 as the bytes of the record divided by 255. More than white is cut off on the screen and not before.

## Tried above

- rung 1: the page of the record (fopdoc, WTHR) names the two colours and gives no meaning. The pages of the GECK Wiki on an image space are not in the archive. An extract of the page ImageSpace in the results of a search names a value that scales the sunlight and the moonlight.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender and, for New Vegas, JIP LN and JohnnyGuitar NVSE. A plugin of this project's own with a worldspace: one cell of flat ground without a texture, a climate with one weather, and an image space with every value at what the page of the record gives for no change. The weather has no clouds, no fog closer than the far end of the cell, and the same colours at all times of the day. On the ground stand cards of one flat grey, made by code, with the bytes 64, 128, 192 and 255, each in three turns: one faces the place of the sun at noon, one is turned away from it by 60 degrees, and one stands with its back to it. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of the card. The picture stays private.

1. Read every card at noon with the light around at 64 and the sun at 128, both grey, then with 128 and 192, and then with each of the two lights black.
2. Repeat the first pair with the value of the image space that scales the sun at 0.5, 1, 1.5 and 2.5, and once with every other value as the main worldspace of the game has it.
3. Repeat the first pair at midnight.
4. Repeat it at midnight and at noon with a weather that has black colours at these two times and none for them, and the same ones as before at the other four.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| card | int | none | The byte of the card |
| turn | float | degrees | From the way to the sun |
| around | int | none | The byte of the light around |
| sun | int | none | The byte of the sunlight |
| scale | float | none | The value of the image space |
| brightness | float | share of white | What the card shows, as the byte on the screen divided by 255 |

## Expected

1: with 64 and 128 the white card shows 0.25 with its back to the sun, 0.5 at 60 degrees and 0.75 when it faces it, and the card of 128 half of each. With 128 and 192 the white card is cut off at white, and the card of 64 shows 0.31. With one light black the other one is left alone. 2: the part of the sun follows the value, and that of the light around does not. 3: as at noon, without a direction that this request can predict. 4: at midnight as at 22:00, and at noon as at 10:00.

## Proved wrong by

A card at 60 degrees that shows the mean of the light of the two others and not of their numbers, a card of 64 that is cut off before it is white, or a sun that does not follow the value of the image space.

## Result

Not run yet.
