---
id: quest-stage-items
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

# Observation: which items of a stage run

## Question

When a stage with several items is set, which items run, in which order, and what does a second setting do?

## Hypothesis

Every item whose conditions hold runs, from the first to the last. Without the mark for repeated stages a second setting runs nothing, not even an item that did not run the first time.

## Tried above

- rung 1: the description of the record shows a list of items with conditions; the tutorials use one item for each stage.

## Inputs

The original game with xNVSE, a new game, and a plugin of this project's own. Two quests that differ in the mark Allow Repeated Stages. Stage 10 has three items; the first tests that a global A is 1, the second has no condition, the third tests that a global B is 1. Each script appends its number to a global (times ten plus the number), so that the digits show the order. Stage 30 has two items: the first is marked Complete Quest, and its script stores what GetQuestCompleted returns and sets a global C to 1; the second tests that C is 1. Set A to 1 and B to 0 and set stage 10. Then set B to 1 and set stage 10 again. Then set stage 20, and then stage 10. Read the global and GetStage after each step. Last, set stage 30 and read what its first script stored and whether its second item ran.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| repeat_mark | bool | none | Whether the quest allows repeated stages |
| step | order | none | Number of the step |
| digits | int | none | The global that shows which items ran, in order |
| stage | int | none | What GetStage returns |
| completed_seen | bool | none | What the first script of stage 30 stored |
| second_ran | bool | none | Whether the second item of stage 30 ran |

## Expected

Without the mark: 12 after the first step and no change later. With the mark: 12, then 12123, then the same with 123 once more. GetStage is 20 after the fourth step in both. The second item of stage 30 runs. What the first one stored tells whether the mark comes before the script.

## Proved wrong by

A first step that gives 1 or 2 alone, or a repeated stage that runs without the mark.

## Result

Not run yet.
