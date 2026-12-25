---
id: actor-task-wander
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

# Observation: how a person wanders and what he picks in a sandbox

## Question

How far does a person in a Wander walk at a time, how long does he stand, does he leave the radius, and how does a person in a Sandbox choose between a chair, an idle marker and walking?

## Hypothesis

The points are spread evenly inside the radius. He stands for a few seconds. In a Sandbox he chooses among the things within 512 units of him, and takes the one that he has not used for the longest time.

## Tried above

- rung 1: the tutorial gives the search distance of 512 units and says that he wanders or stands without things to use. The pages Wander Package and Sandbox Package are not saved.

## Inputs

The original game with xNVSE and a person on flat ground, with one Wander round his place in the editor, radius 50, 512 and 2,000, 20 minutes each. Note the place twice a second. Then a Sandbox with the same radii and four things 300, 500, 700 and 1,500 units away: two chairs and two idle markers.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| radius | int | units | Radius of the place |
| leg | float | units | Length of the way between two stops |
| stand | duration | seconds | Time at a stop |
| farthest | float | units | Greatest distance to the middle |
| used | id | none | Which of the four things he used |
| use_distance | float | units | Distance to that thing when he chose it |

## Expected

No stop lies outside of the radius. In the Sandbox no thing is chosen from more than 512 units away, so the one at 1,500 units only after he has come nearer by chance.

## Proved wrong by

A stop at more than the radius from the middle, or a thing chosen from 1,000 units away.

## Result

Not run yet.
