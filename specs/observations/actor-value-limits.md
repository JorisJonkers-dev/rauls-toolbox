---
id: actor-value-limits
spec: actors/actor-values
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

# Observation: the lowest and the highest value a rule uses

## Question

What are the limits of the primary statistics, of the skills and of the percentages, and does the current value itself stop there?

## Hypothesis

A primary statistic is cut to 1 and 10, a skill to 0 and 100, and a resistance to 0 and 100 when a rule reads it. Damage Resistance is the exception: it has no lowest value of 0. The stored value goes on past the limits.

## Tried above

- rung 1: the page of GetThresholdedActorValue gives 1 to 10 for Charisma, the list of statistics gives 0 to 10 for all seven. No page gives the limits of the other values.

## Inputs

The original game with xNVSE and the plugin that adds GetThresholdedActorValue, a new game. For Strength, Charisma, Luck, Barter, Guns, Damage Resist, Poison Resist, Critical Chance and Speed Mult of the player, and for Health of another person (the value kills at 0): force the value to -20, 0, 1, 10, 50, 100 and 200 in turn, and read the current value and the cut value each time.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| actor_value | enum | none | Number of the actor value |
| forced_to | float | points | The number given to Force |
| current_value | float | points | What GetActorValue returns |
| cut_value | float | points | What GetThresholdedActorValue returns |

## Expected

For Charisma the cut value is 1 for -20 and 0, and 10 for 50, 100 and 200; the current value follows the forced number.

## Proved wrong by

A cut Charisma of 0 for a forced 0, or a current value that stops at a limit.

## Result

Not run yet.
