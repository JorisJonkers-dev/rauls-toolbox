---
id: quest-complete-stage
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

# Observation: what a stage does that completes the quest

## Question

When a stage with the mark Complete Quest is set, does its result script run, and does the quest go on running?

## Hypothesis

The result script runs, and the quest goes on running with its state set to completed.

## Tried above

- rung 1: two tutorials contradict each other on the script, and one of them contradicts the page on quest scripts on the running.

## Inputs

The original game with xNVSE, a new game, and a plugin of this project's own. The plugin has three quests with one stage each: marked Complete Quest, marked Fail Quest, and unmarked. The result script of each adds 1 to a global of its own. Each quest has a script with a delay of 1 second that adds 1 to a second global. Start the three quests, wait 5 seconds, set the three stages, and wait 10 seconds. Read the globals before the stages, right after them, and at the end. Read running, completed and failed of each quest.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| stage_mark | enum | none | Unmarked, complete or fail |
| result_runs | count | none | How often the result script has run |
| runs_after | count | none | How often the quest script ran in the 10 seconds after the stage |
| running | bool | none | What GetQuestRunning returns |
| completed | bool | none | What GetQuestCompleted returns |
| failed | bool | none | What GetQuestFailed returns |

## Expected

One run of each result script, about ten runs of each quest script after the stage, and running true for all three. Completed is true for the first quest and failed for the second. Whether completed is true for the failed quest too answers what failing turns on.

## Proved wrong by

A result script that did not run, or a quest that is not running at the end.

## Result

Not run yet.
