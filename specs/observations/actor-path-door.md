---
id: actor-path-door
spec: world/ground-for-paths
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

# Observation: how a person goes through a door to another cell

## Question

At which place does a person use a door to another cell, how long is he gone, where does he appear, does he do it without the player near, and what does he do at a locked door?

## Hypothesis

He walks to the triangle of the door, is in the other cell within a second or so, appears at the place of arrival, and goes on. A locked door he passes with the key or as its owner, and otherwise he takes another way or is stuck.

## Tried above

- rung 1: the pages say that the door is used from its triangle, and give the place of arrival. What a locked door does is said for the player only.

## Inputs

The original game with xNVSE and a person with a Travel to a marker in an interior, through a door from the cell of the player. Cases: the player outside, inside, and in a third cell; the door open, locked without a key, locked with the key in his pack, locked and owned by him, locked and owned by his faction; with and without a second door that is open and 5,000 units further. A locked door without a second one shows whether the search leaves it out (he does not set off) or only counts it as dearer (he walks up to it). Note his place 10 times a second, and the state of the lock before and after.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| player_where | enum | none | Outside, inside or elsewhere |
| door_case | enum | none | Open or one of the four locked cases |
| second_door | bool | none | Whether there is a second way |
| use_distance | float | units | Distance to the middle of the door triangle when he leaves the cell |
| gone | duration | seconds | From leaving the one cell to being in the other |
| arrival_distance | float | units | Distance to the place of arrival in the first frame there |
| went_through | enum | none | First door, second door or none |
| nearest_to_door | float | units | Smallest distance to the first door, when he goes through none |
| lock_after | bool | none | Whether the door is locked afterwards |

## Expected

The arrival distance is about 0 in all cases, also with the player elsewhere. Without the key and without a second door he does not set off.

## Proved wrong by

A person who waits at the door until the player goes through it, or one without the key who walks up to a locked door.

## Result

Not run yet.
