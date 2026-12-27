---
id: image-space-curve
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

# Observation: what the colours of an image space do to a picture

## Question

Which number does a card of a known colour show for each of saturation, average brightness, contrast, brightness and tint, in which order do they count, are they done in the numbers of the screen or in those of light, and does a number count whose mark is not set?

## Hypothesis

As C13 says it: in the numbers of the screen, first the saturation, then the tint on the brightness of the point, then the brightness, then the contrast around its average. The marks do not matter.

## Tried above

- rung 1: extracts of the page ImageSpace of the GECK Wiki describe the ends of each number and give no formula and no order. They say of the average brightness that it makes bright and dark parts stronger and that a negative one exchanges them, which would be the work of the contrast.
- rung 2: the files give the numbers and not what they do ([image-space-fields](image-space-fields.md)).

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender. A plugin of this project's own with one room without lamps, fog or a template: its light around is white, so that a card shows its own colour. In it stand cards of one flat colour, made by code: grey with the bytes 32, 64, 128, 192 and 255, and full red, green and blue. The room has an image space whose numbers are all neutral: factors 1, shares 0, average brightness 0.5, all four marks set. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of a card. The pictures stay private.

1. Read every card with the neutral image space.
2. Change one number at a time and read every card: saturation 0, 0.5 and 2; contrast 0.5 and 2 with an average of 0, 0.25 and 0.5; brightness 0.5 and 1.5; tint orange (1, 0.5, 0) with a share of 0.25, 0.5 and 1.
3. Two at a time, for the order: saturation 0 with the orange tint at 0.5; brightness 1.5 with contrast 2 around 0.25; the orange tint at 0.5 with contrast 2 around 0.25.
4. The numbers of 2 with no mark set, and with only their own mark.
5. For five image spaces of the main plugin, all numbers of one at once.
6. In the game as it is: a fire in a barrel in the Capital Wasteland, in the usual weather there, at noon and at 23:00. Which red, green and blue does the brightest part of the flame show, and which its edge?

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| card | id | none | The card, by its colour |
| number | enum | none | Which number is not neutral |
| value | float | none | Its value |
| marks | int | none | The marks that are set |
| shown | float | share of white | Red, green and blue on the screen, each as the byte divided by 255 |

## Expected

The grey card of 128 shows 0.5 with every saturation, 0.75 with a brightness of 1.5, 0.75 with a contrast of 2 around 0.25, and (0.5, 0.375, 0.25) with the orange tint at 0.5. With brightness 1.5 and contrast 2 around 0.25 it is cut off at white; in the other order it would be 1.13 as well, so the card of 64 decides: 0.5 and not 0.38. All is the same with other marks. The flame is orange at noon. At 23:00 its red, green and blue are less than a third of the brightest of them apart.

## Proved wrong by

With the orange tint at 0.5, a green of the card of 128 that is not 0.38: 0.5 would be a flat cover, and 0.40 to 0.44 would be the numbers of light. Or a number that does nothing without its mark. Or a flame that is as orange at 23:00 as at noon: then what shines by itself does not take part in the colours of a place, or is so much brighter than white that it is cut off.

## Result

Not run yet.
