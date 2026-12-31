---
id: image-space-eye
spec: weather/image-spaces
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

# Observation: the eye, the glow and the factor of the sun

## Question

What does the eye of the game measure, at which brightness does it aim, how fast does it get there, how much of the picture can it change, and how do the glow and the factor of the sun follow from their numbers?

## Hypothesis

The eye measures the mean brightness of the picture before the colours of the image space and moves it towards its aim, up to the highest brightness of its number. With 0 there it does nothing. The factor of the sun multiplies the sunlight before that.

## Tried above

- rung 1: the extracts of the page ImageSpace of the GECK Wiki contradict each other on the highest brightness, and one of them says of the aim only that other values than the usual break the picture.
- rung 2: the files give the numbers alone.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender. The room, the cards and the worldspace of [image-space-modifiers](image-space-modifiers.md).

1. In the room, with the highest brightness of the eye at 0, 0.5 and 1 and its aim at 0.5, 1 and 1.4: read the card of 128 when it fills a tenth of the picture and the rest is black, white, and grey 64.
2. Turn from the white wall to the black one with a speed of 0.5, 1 and 3. Read the card every quarter of a second for ten seconds.
3. Outside at noon with the factor of the sun at 0.5, 1 and 2.5, with the highest brightness of the eye at 0 and at 1. Read the cards that face the sun and that stand with their back to it.
4. A small white square on black with the strength of the glow at 0, 1 and 2, its beginning at 0.2 and 0.6, and a radius of 1, 4 and 7. Read the brightness along a line away from the square.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | int | none | Which of the four |
| surround | int | none | The byte of the rest of the picture |
| seconds | float | seconds | Since the turn |
| distance | int | points | From the edge of the square |
| shown | float | share of white | The brightness on the screen |

## Expected

1: the card is brighter in front of black than in front of white, more so with a higher aim, and always the same with a highest brightness of 0. 2: twice the speed takes half of the time. 3: without the eye the card in the sun follows the factor and the one with its back to it does not. 4: the glow is twice as bright with twice the strength and wider with a greater radius.

## Proved wrong by

A card that is the same in front of black and of white with every number, or a factor of the sun that changes nothing with the eye off.

## Result

Not run yet.
