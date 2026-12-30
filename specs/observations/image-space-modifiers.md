---
id: image-space-modifiers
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

# Observation: what of a modifier counts, and how several go together

## Question

Which moment of a modifier that does not change counts, how does a value go from one moment to the next, what becomes of the tint of the image space and of several modifiers, how do two times of the day of a weather go together, and does a cell outside that names an image space get it?

## Hypothesis

C7, C8, C9, C11 and C12: the first moment, a straight line, the tint of the modifiers in the place of the old one, a mean by share between two times of the day, and that of the worldspace everywhere outside.

## Tried above

- rung 1: an extract of the page ImageSpace Modifiers of the GECK Wiki says how the tints of several modifiers go together, and nothing of the tint of the image space or of a weather.
- rung 2: the files show that the second moment of most modifiers of weathers is a default ([image-space-fields](image-space-fields.md)).

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender. The room and the cards of [image-space-curve](image-space-curve.md), and a worldspace of the same plugin with one flat cell, a climate with one weather, and the same cards.

1. In the room, a modifier that does not change with an orange tint at its first and a blue one at its second moment. Read the card of 128 after 1, 5 and 30 seconds.
2. A modifier of ten seconds whose brightness goes from 1 to 0 and back to 1 at half of the way. Read the card every half second.
3. An image space with a green tint at 0.5. On it a modifier with a blue tint at 0.25, then two modifiers, orange at 0.5 and blue at 0.25, then the same two in the other order.
4. In the worldspace, a weather whose modifier has an orange tint at 0.5 for the day and a blue one at 0.5 for the setting of the sun, and nothing for noon, the night and midnight. Read the card of 128 every five minutes of the game for a whole day.
5. The cell outside names an image space with a saturation of 0 and the worldspace one that is neutral. Read the red card.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | int | none | Which of the five |
| moment | float | seconds or hours | Since the modifier is on, or the time of the game |
| shown | float | share of white | Red, green and blue of the card on the screen |

## Expected

1: orange at all three times. 2: a straight fall and rise. 3: blue at 0.25 without green, then twice the same colour, two parts of orange and one of blue at a share of 0.5. 4: from orange to blue without a time at which the card is grey, and grey at night. At noon it is orange. 5: the card stays red.

## Proved wrong by

A card that turns blue in the first step, one that is grey between the two times of the day, or a card in the last step that is grey.

## Result

Not run yet.
