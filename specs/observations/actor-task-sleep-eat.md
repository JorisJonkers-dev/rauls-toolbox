---
id: actor-task-sleep-eat
spec: actors/tasks-of-a-person
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2027-01-02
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

# Observation: what a task to eat, to sleep or to use something does at a piece of furniture

## Question

Is a person whose Sleep, Eat or Use Item At names a piece of furniture on a mark of it also when the radius of the place is above 0, what does he do when the hours of the task are over, and what does such a task do at a place that is no piece of furniture?

## Hypothesis

He is on a free mark of the piece whatever the radius says, one person to each mark. When the hours are over he gets up where he lay and the mark is free. At a place that is no piece of furniture the task does nothing that can be named, and a Sleep that looks for a bed by itself takes the nearest one within its radius. A bed that is switched off is left alone: the task is not taken while it is off, and he gets up from it.

## Tried above

- rung 1: the pages Sleep Package, Eat Package and Use Item At Package of the GECK Wiki were tried on 2027-01-02 and did not open; the site refuses automated reads, and no saved copy could be read. The record page of PACK (`crates/nvdata-records/layouts/fnv/pack.json`) names the kinds and the places and says nothing of what they do.

## Inputs

The original game with xNVSE and a person in a cell with two beds, one bed and one chair. Give him a Sleep that names the first bed with radius 0, then the same with radius 200 and radius 512, each from an hour for two hours, and note his place and his pose twice a second from before the hour until after it ends. Then a Sleep with a place of the kind 4 near the type of beds, radius 512, with both beds within it and then with only the farther one within it. Then an Eat that names the chair, and a Use Item At whose place is where he stands. Note whether he is on a mark, which one, and what he does in the first tick after the hours are over. Then, while he is on the first bed in the hours of his Sleep, switch that bed off, and note whether the task is dropped and he gets up; switch it on again, and note whether he is on a mark of it again.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| kind | enum | none | Kind of the task |
| radius | int | units | Radius of the place |
| on_mark | bool | none | Whether he is on a mark of the piece |
| mark_taken | bool | none | Whether another person was on the mark he went to |
| up_after | duration | seconds | Time from the end of the hours until he is on his feet |
| off_after | duration | seconds | Time from the bed being switched off until he is on his feet |
| on_again | bool | none | Whether he is on a mark of the bed after it is switched on again |
| bed_chosen | id | none | Which of the two beds a Sleep with a place of the kind 4 took |
| distance_chosen | float | units | Distance to that bed when he chose it |

## Expected

He is on a mark in every radius, and on his feet within a few seconds after the hours end. Of the two beds he takes the nearer one. A bed that is switched off under him is left alone: he is on his feet within a few seconds, and on a mark of it again when it is switched on.

## Proved wrong by

A person beside his bed at a radius above 0 while his task names it, two people on one mark, the farther bed taken while the nearer one is free, or somebody who stays on a mark of a bed that is switched off, or whose task is taken while the bed is off.

## Result

Not run yet.
