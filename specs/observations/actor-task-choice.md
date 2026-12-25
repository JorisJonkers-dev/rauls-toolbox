---
id: actor-task-choice
spec: actors/tasks-of-a-person
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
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

# Observation: which task of the list a person takes, and when he looks again

## Question

In which order is the list of tasks searched, does the first task that holds win, how much time passes until a change of the conditions is noticed, and what does a person do for whom no task holds?

## Hypothesis

The list is searched from the first to the last, the first task that holds is taken, the list is looked at every few seconds of real time, and a person without a task stands where he is.

## Tried above

- rung 1: the pages on adding and removing tasks show that the place in the list counts. The pages AI Package and EvaluatePackage are not saved.

## Inputs

The original game with xNVSE, a new game and a person made for the test in an interior cell, with three tasks: a Travel to marker A with the condition that a global is 1, a Travel to marker B with the condition that a second global is 1, and a Wander without a condition. Set the globals to each of the four pairs, first (0, 0). For each change measure the real time and the game time until the current task reads back as another one, at a time scale of 30 and of 1. Then the same without any call that asks for a new choice and with one. Then remove all three tasks and note the place and the direction for 60 seconds.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| globals | enum | none | Which of the two globals is 1 |
| task_place | count | none | Place in the list of the task that runs, from 0 |
| delay_real | duration | seconds | From the change of the global to the change of the task |
| delay_game | duration | hours | The same on the game clock |
| asked | bool | none | Whether a script asked for a new choice |
| moved_without_task | float | units | Distance covered in 60 s with an empty list |

## Expected

With both globals at 1 the first task runs. The delay is the same in real time at both time scales and at most some seconds.

## Proved wrong by

The second task running while both globals are 1, or a delay that follows the game clock.

## Result

Not run yet.
