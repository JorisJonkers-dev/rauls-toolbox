---
id: actor-task-arrival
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

# Observation: when a journey is done, what follows, and how fast it goes

## Question

At which distance from its place is a Travel done, what does the person do when the choice gives the same task again, and how fast does he walk and run?

## Hypothesis

It is done at the radius of the place. The person then stands there and does not start again while he is inside. When there is no way, it is done at once, and with the mark 0x2 it is never done.

## Tried above

- rung 1: the page on the end of a task names the reasons and no distance.

## Inputs

The original game with xNVSE and a person made for the test on flat ground, with one Travel to a marker 3,000 units away. Radius 0, 64, 128, 512 and 2,000. Note where he is when the block for the end of the task runs, how often it runs in the next 60 seconds, and where he stands at the end. Then the same with a marker that cannot be reached, with and without the mark 0x2, for 120 seconds. In the runs with radius 0 note his place twice a second, walking, with the mark always run and with the mark always sneak, with and without a weapon in hand, and read the settings for the movement and his Speed Mult.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| radius | int | units | Radius of the place |
| distance_done | float | units | Distance to the marker when the task is done |
| distance_rest | float | units | Distance to the marker 60 s later |
| done_count | count | none | How often the task was reported done |
| gait | enum | none | Walking, running or sneaking |
| weapon_in_hand | bool | none | Whether a weapon is drawn |
| speed | float | units per second | Speed on the middle part of the way |
| must_reach | bool | none | Whether the mark 0x2 is set |
| reachable | bool | none | Whether there is a way |

## Expected

The distance at the end is close to the radius, and for a radius of 0 within some tens of units. Without a way the task is done within a few seconds; with the mark 0x2 the count of ends stays 0 and no distance is noted.

## Proved wrong by

A person who walks to the middle with a radius of 512, or a task with the mark 0x2 that is done although there is no way.

## Result

Not run yet.
