---
id: quest-objective-states
spec: quests/stages-and-objectives
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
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

# Observation: the two marks of an objective

## Question

What do the functions that show and complete an objective do to an objective in each of its four states, and what does each do to the quest?

## Hypothesis

The two marks are independent. Completing an objective that was not shown does not show it and does not start the quest. Hiding a completed one keeps the mark completed.

## Tried above

- rung 1: the pages say that showing an objective starts the quest; they say nothing on the other cases.

## Inputs

The original game with xNVSE, a new game, and a plugin of this project's own. Five quests that are not running, each with one objective. On each do one of these: show; complete; show then complete; complete then show; show, complete, then hide. After each step read displayed and completed of the objective and running of the quest, and look whether the quest is in the list of the Pip-Boy.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| sequence | enum | none | Number of the sequence, 1 to 5 |
| step | order | none | Number of the step in the sequence |
| displayed | bool | none | What GetObjectiveDisplayed returns |
| completed | bool | none | What GetObjectiveCompleted returns |
| running | bool | none | What GetQuestRunning returns |
| in_pip_boy | bool | none | Whether the quest is in the list |

## Expected

Sequence 2 leaves displayed, running and in_pip_boy false and completed true. Sequence 5 ends with completed true.

## Proved wrong by

A quest that starts by completing an objective that was never shown, or a mark that changes together with the other.

## Result

Not run yet.
