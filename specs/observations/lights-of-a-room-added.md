---
id: lights-of-a-room-added
spec: light/rooms-and-lamps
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

# Observation: how the lights of a room and its fog come together

## Question

What number does a surface in a room show that has several lights on it, and what number does it show behind half of a fog?

## Hypothesis

The numbers of all lights are added, with 1 for the byte 255, and multiplied with that of the surface. The fog is mixed with that product, in numbers too.

## Tried above

- rung 1: the pages of the records (fopdoc, CELL, LGTM and LIGH) name the values and say nothing of how they come together.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender and, for New Vegas, JIP LN and JohnnyGuitar NVSE. A plugin of this project's own with one room: a box of flat grey surfaces, made by code, without a sound, a person or anything else in it. Its image space has every value at what the page of the record gives for no change. On one wall hang five cards with the bytes 0, 64, 128, 192 and 255, each turned to the middle of the room. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of the card. The picture stays private.

1. The light around at 64 and everything else black. Then a grey lamp of 64 at half its radius, with the fades 1, 2 and 4. Then two and four such lamps in the same place.
2. The directed light at 64 straight onto the cards, with the light around at 0 and at 64, and then with one lamp too.
3. The light around at 128, no lamp, and a fog of 128 from 0 to twice the distance of the cards with the powers 0.5, 1 and 2, and then the same with a black fog.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| card | int | none | The byte of the card |
| around | int | none | The byte of the light around |
| directed | int | none | The byte of the directed light |
| lamps | int | none | How many lamps hang there |
| fade | float | none | The fade of each |
| fog_power | float | none | The power of the fog, 0 for none |
| brightness | float | share of white | What the card shows, as the byte on the screen divided by 255 |

## Expected

1: the white card shows 0.25, then 0.375 with one lamp, 0.5 with its fade at 2 and 0.75 at 4. Two lamps are as one with the fade 2, and four as one with 4. 2: 0.25 and 0.5, and 0.125 more with the lamp. 3: with the power 1 the black card shows 0.25 and the white one 0.5; with 0.5 the black one shows 0.35, and with 2 it shows 0.125.

## Proved wrong by

Two lamps that show less than twice the number of one, a fade of 2 that shows less than a fade of 1 twice, or a black card in half of a fog that is brighter than half of the fog.

## Result

Not run yet.
