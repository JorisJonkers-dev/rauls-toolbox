---
id: person-worn-choice
spec: actors/looks-of-a-person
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

# Observation: which garments a person wears and what they hide

## Question

Which of the garments that a person starts with are on them, and which parts of the race are no longer drawn then?

## Hypothesis

Of two garments with a place in common one for the upper body is worn before one that is not, then the one with the higher threshold, then the one with the higher resistance, then the one with the higher value, then the one with the lower number. A garment on the head, the upper body or a hand takes the place of that part of the race. A garment with a model for men alone is worn by a woman in that model. Bare skin in the model of a garment has the texture and the colour of the race of the wearer.

## Tried above

- rung 1: read the descriptions of the records and searched for the choice of clothes. They list the fields and not the choice.
- rung 2: the records do not say what is worn.

## Inputs

The original game with xNVSE, a new game, and a plugin of this project's own with made-up garments and made-up people in an empty cell. All models are flat boards of one colour for each garment, made by code. People: (1) two garments for the upper body with values of 5 and 30 and no guard; (2) thresholds of 0 and 4 with values of 30 and 1; (3) the same threshold, resistances of 0 and 10; (4) two that are alike in everything; (5) a suit for the body and both hands with a threshold of 2 beside armour for the body with 4 and a glove; (6) a woman with a garment that has a model for men alone; (7) one garment for each of the places 0 to 4 on five people. (8) Two people of races with a red and a blue body in a garment with one shape that is marked as skin. (9) A suit for the body and both hands with a threshold of 2 beside a glove with 9. A script asks for each garment whether it is worn.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| person | enum | none | Number of the case |
| garment | enum | none | Number of the garment in the case |
| is_worn | bool | none | Whether the script says that it is worn |
| part_shown | bool | none | Whether the part of the race in that place is seen |
| skin | enum | none | Which colour the marked shape has: its own, red or blue |

## Expected

Case 1 wears the one for 30. Case 2 wears the one with 4. Case 3 wears the one with 10. Case 4 wears the first record. Case 5 wears the armour and the glove. Case 6 wears the garment. No part of case 7 is seen where a garment is. The skin of case 8 is red and blue. Case 9 wears the suit and not the glove.

## Proved wrong by

Any other garment that is worn, two that share a place and are both worn, or a part that is seen through its garment.

## Result

Not run yet.
