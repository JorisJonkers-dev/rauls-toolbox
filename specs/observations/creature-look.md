---
id: creature-look
spec: actors/looks-of-a-creature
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

# Observation: how large a creature is, what its template gives, by what it moves and what it does without

## Question

What does the base scale of a creature change? Which parts of its look does each mark of a template give? Does its head turn to somebody who comes near while it stands? What is seen of a creature when one of its models has no file?

## Hypothesis

The claims C3, C4, C6 and C7 of the spec: the base scale makes the creature larger in all three directions. The mark for the model gives the skeleton and the models, and the mark for the numbers of the fight gives the base scale. The head stays as the movement has it. A model without a file is left out.

## Tried above

- rung 1: read the description of the record. It has the names of the fields and of the marks alone.
- rung 2: the records hold the numbers and the marks. How often a record repeats the values of its template is in observation:creature-files-counted, and that is the work of an editor.

## Inputs

The original game with xNVSE, a new game, and a plugin of this project's own with made-up models: a block with a skeleton of three bones, the last one named like a head, and a movement to stand in which it does not move. One creature has a base scale of 1, one of 2 and one of 0.5. A fourth is as large as the second and is the template of three others with another model and a base scale of 1: one with the mark for the model, one with the mark for the numbers of the fight, one with that for the traits. An eighth is the first one with a second model in its list that has no file. None has any behaviour. A board with marks at every 10 units stands beside each of them. The player comes from 1,000 units to 100.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| scale | float | none | The base scale in the record |
| mark | enum | none | Which of the three marks the creature has, or none |
| height | float | units | The top of the block above the ground |
| width | float | units | The width of the block |
| is_of_template | bool | none | Whether the model is that of the template |
| is_whole | bool | none | Whether the block of the eighth creature is seen |
| turned | float | degrees | How far the last bone turned while the player came |

## Expected

Height and width are 2 and 0.5 times those of the first creature. The one with the mark for the model has the model of the template and its own size. The one with the mark for the numbers has its own model and the size of the template. The one with the mark for the traits has nothing of it that is seen. No bone turns. The eighth creature looks like the first.

## Proved wrong by

A height or width that is off by more than 2 percent, a part that is not as said, or a bone that turns by more than 2 degrees.

## Result

Not run yet.
