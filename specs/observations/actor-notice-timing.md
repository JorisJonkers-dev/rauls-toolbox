---
id: actor-notice-timing
spec: actors/noticing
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

# Observation: how often a person looks, and how long he searches

## Question

How much time lies between two values of one pair, how long after the value is above 0 does a person act, and how long does he search before he gives up?

## Hypothesis

A new value comes several times a second. The person acts at the first value above 0. He searches for some tens of seconds at the place where he last saw the player.

## Tried above

- rung 1: the pages name the places that a person keeps of a target and say that the place last seen follows in every frame. No page gives an interval or a time to give up.

## Inputs

The original game with xNVSE and the plugins that give the value and the places of a target. An enemy made for the test in an empty interior with one wall. First: put the player from behind the wall into plain sight at 500, 2,000 and 4,000 units, let him walk slowly to and fro there, so that the value always has a reason to change, and read it in every frame for 10 seconds; the same with 1 and with 20 other people in the cell. Then: let the enemy begin the fight, put the player behind the wall and then to another cell, and note what the enemy does until his fight ends. Repeat with a player who is only heard and never seen.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| people | count | none | People in the cell |
| distance | float | units | Distance at the appearance |
| interval | duration | seconds | Time between two changes of the value |
| to_notice | duration | seconds | From the appearance to a value above 0 |
| to_act | duration | seconds | From a value above 0 to the start of the fight |
| search_time | duration | seconds | From losing the player to the end of the fight |
| search_distance | float | units | Greatest distance to the place last seen while he searches |
| task_after | bool | none | Whether he goes back to his task |

## Expected

The interval is below one second and grows with the number of people.

## Proved wrong by

A person who acts later than one second after the value is above 0.

## Result

Not run yet.
