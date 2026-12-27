---
id: person-template-looks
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

# Observation: what a person takes from a template and how tall they are

## Question

Which parts of a look does each mark of a template give, and how do the height of a race and of a person go together?

## Hypothesis

The mark for traits gives sex, race, face, hair, colour of the hair, eyes, head parts and height. The mark for the model gives the skeleton. The mark for the things gives the clothes. The heights are multiplied, and the body grows in all three directions.

## Tried above

- rung 1: read the descriptions of the records and searched for the marks. The names of the marks are public, and what each gives is not listed.
- rung 2: the records hold the marks alone.

## Inputs

The original game with xNVSE, a new game, and a plugin of this project's own. The template is a woman of a made-up race with a height of 1.1 whose own height is 1.1, with one hair, one colour of hair, one garment and a changed face. Three people name her as their template and have another sex, race, hair, colour, garment and face of their own: one with the mark for traits, one with that for the model, one with that for the things. A board with marks at every 10 units stands beside each of them.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| mark | enum | none | Which of the three marks the person has |
| part | enum | none | Sex, race, hair, colour of the hair, face, garment or height |
| is_of_template | bool | none | Whether the part is that of the template |
| height | float | units | The top of the head above the ground |
| width | float | units | The width of the shoulders |

## Expected

The person with the mark for traits has everything of the template but the garment. The one with the mark for the model has nothing of it that is seen. The one with the mark for the things has the garment. The template is 1.21 times as tall and as wide as somebody with both heights at 1.

## Proved wrong by

A part that is not as said, or a height or width that is off by more than 2 percent.

## Result

Not run yet.
