---
id: lamp-falloff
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

# Observation: how bright a lamp is at a distance

## Question

How does the brightness of a surface follow from the distance to a lamp, its radius, its exponent and its fade?

## Hypothesis

One minus the distance divided by the radius, raised to the exponent, times the fade, and nothing beyond the radius. The number that the reference has for its radius is added to that of the lamp.

## Tried above

- rung 1: the page of the record (fopdoc, LIGH) names the values and gives no meaning; the page Light of the GECK Wiki is not in the archive.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender and, for New Vegas, JIP LN and JohnnyGuitar NVSE. A plugin of this project's own with one room: a box of flat grey surfaces, made by code, without a sound, a person or anything else in it. The light around and the directed light of the room are black, and it has no fog. Eleven white cards stand at a tenth, two tenths and so on up to one and a tenth of the radius of 512 units from one white lamp, each turned to it and none before another. Read all of them with the exponents 0.5, 1 and 2, with the fade 0.5, 1 and 2, and with the colour at a half. Then with these lamps, one at a time: one whose reference has -256 for its radius; one that takes light away, beside a light around of 128; one with the mark that it is off at the start; and a spot with the angle 60, whose reference is not turned, with cards on all six sides of it. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of the surface. The picture stays private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| distance | float | units | From the lamp to the card |
| exponent | float | none | The exponent of the lamp |
| fade | float | none | The fade of the lamp |
| of_the_place | float | units | The number of the reference for its radius, 0 for none |
| brightness | float | share of white | What the card shows |
| is_lit | bool | none | Whether a card is brighter than without the lamp |
| side_of_the_spot | enum | none | The axis of the reference along which the spot shines |
| width_of_the_cone | float | degrees | The angle between the two edges of the spot |

## Expected

With the exponent 1 the cards lie on a straight line from full to nothing. With -256 for the reference the cards from half way on are black. With twice the fade a card is twice as bright, up to white. The lamp that takes light away makes each card darker by as much as it would make it brighter without that mark. The lamp that is off at the start lights no card. The spot lights the cards on one of its six sides and none on the others.

## Proved wrong by

A card beyond the radius that is lit, the same row of numbers for two exponents, a reach of 512 units or none at all with the number of the reference, a brightness that does not follow the fade, a lamp with the mark to take light away that leaves the cards as they are, or a spot that lights cards on opposite sides.

## Result

Not run yet.
