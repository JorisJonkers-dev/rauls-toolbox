---
id: actor-task-schedule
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

# Observation: what the hour and the duration of a task count

## Question

In which unit are the time and the duration of a task, does -1 mean any time, does a schedule go on past midnight, and what does the day of the week refer to then?

## Hypothesis

Both are full hours of the game clock, and the time -1 is any. A task that began before midnight goes on after it, and the day is that on which it began.

## Tried above

- rung 1: the record page gives five numbers without units, and one tutorial says that any time with a duration of 0 is always active.

## Inputs

The original game with xNVSE and a person made for the test with two tasks: a Travel to marker A with a schedule and a Travel to marker B at any time. Give the first task in turn: time 8 and duration 4; time 22 and duration 8; time 22, duration 8 and day 1 (Monday); time 8 and duration 0; time -1 and duration 4. For each, set the clock to every full hour and half hour of Monday and Tuesday and note after a new choice which task runs.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| time | int | as stored | Time in the schedule |
| duration | int | as stored | Duration in the schedule |
| day | int | as stored | Day of the week in the schedule |
| clock | float | hours | Game clock at the choice |
| clock_day | enum | none | Day of the game at the choice |
| scheduled | bool | none | Whether the task with the schedule runs |

## Expected

Time 22 with 8 holds from 22 to 6. With day 1 it holds on Tuesday until 6 and not on Monday before 22. Time -1 with 4 holds at every hour. No page says what a full hour with a duration of 0 does; the guess is that it never holds.

## Proved wrong by

The second case that stops at midnight, or the first that ends at another hour than 12.

## Result

Not run yet.
