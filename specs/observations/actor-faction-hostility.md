---
id: actor-faction-hostility
spec: actors/factions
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

# Observation: who begins a fight and who joins it

## Question

For each aggression and each relation: does a person who has noticed another attack him? For each number for helping: does a third person join?

## Hypothesis

Aggression 0 attacks nobody, 1 enemies, 2 enemies and neutral people, 3 everybody. A helper with 1 joins for an ally, one with 2 for a friend as well, and he takes the enemy of the other as his own.

## Tried above

- rung 1: the record page gives the names of the numbers. The pages AI Data Tab and GetShouldAttack are not saved.

## Inputs

The original game with xNVSE and three people made for the test in a lit empty cell, each in a faction of his own, the second and the third with the aggression 0, unarmed, in sight of each other at 500 units, the player far off and not seen. All four aggressions of the first person times the four relations from his faction to that of the second, the other way neutral: note for 60 seconds whether a fight starts. Then the first attacks the second by script while the third stands by, neutral to the first: all three numbers for helping times the four relations from the third to the second, with the aggression of the third at 0 and again at 1.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| aggression | enum | none | 0 to 3 |
| relation | enum | none | 0 neutral, 1 enemy, 2 ally, 3 friend |
| attacked | bool | none | Whether the first begins a fight |
| delay | duration | seconds | From being in sight to the start of the fight |
| assistance | enum | none | 0 to 2 |
| helper_relation | enum | none | From the third to the second |
| helper_aggression | enum | none | Of the third, 0 or 1 |
| joined | bool | none | Whether the third joins |
| joined_against | id | none | Whom he attacks |

## Expected

A fight in no case for the aggression 0, in 1 case for 1 (enemy), in 2 cases for 2 and in 4 cases for 3. The third joins in no case for the number 0, in 1 case for 1 (ally) and in 2 cases for 2, always against the first.

## Proved wrong by

A person with 1 who attacks somebody neutral, or one with 2 who does not. For helping: a third with 0 who joins, or one with the highest number who does not help an ally.

## Result

Not run yet.
