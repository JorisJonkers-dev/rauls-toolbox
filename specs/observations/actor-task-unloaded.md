---
id: actor-task-unloaded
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

# Observation: where people are when their cell is loaded

## Question

What becomes of a person and his task while his cell is not loaded: is he walked, put at the place of his task, or left where he was?

## Hypothesis

He is put at the place of his task when the cell is loaded, and nothing of the way is worked out.

## Tried above

- rung 1: one page names the four levels at which people are worked on and does not say what happens at them. The list of faults of the original says that some kinds do not put a person at his place in some cases.

## Inputs

The original game with xNVSE and a person with two Travels: marker A from 8 to 20, marker B from 20 to 8, in two exterior cells far apart, and a third marker in an interior. Leave at 19 so that his cell is unloaded, wait until 20, 21 and 23 without coming back, and return on foot, through a door and by fast travel. Note his place and his task in the first frame in which the cell is loaded. The same for a patrol.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| kind | enum | none | Kind of the task |
| return_by | enum | none | On foot, through a door, or by fast travel |
| hours_away | duration | hours | Time on the game clock since the task began |
| distance_target | float | units | Distance to the place of the task when the cell is loaded |
| distance_left | float | units | Distance to where he was when the cell was unloaded |
| level | count | none | Level at which he is worked on before the return |

## Expected

He stands at marker B in all cases one hour after the change.

## Proved wrong by

A person met on the way at the distance that his speed gives.

## Result

Not run yet.
