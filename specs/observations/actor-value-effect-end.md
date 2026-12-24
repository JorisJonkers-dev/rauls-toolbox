---
id: actor-value-effect-end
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

# Observation: what is left of an effect when it ends

## Question

What do the flags Detrimental and Recover of a base effect do to the actor value, while the effect runs and after it?

## Hypothesis

Detrimental takes the magnitude off. With Recover the change is held for the duration and then undone. Without Recover the magnitude is applied once in each second and stays.

## Tried above

- rung 1: the pages on base effects name the flags and say nothing on what they do.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own with four base effects of the archetype Value Modifier on Barter: with and without Detrimental, each with and without Recover. Each sits in one ingestible with magnitude 2 and duration 10 seconds. Set the base of Barter to 50 and damage it by 30. Use one of the four, and read the current value, the temporary modifier and the damage once a second for 15 seconds. Load the save before the next one.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| detrimental | bool | none | The flag of the base effect |
| recover | bool | none | The flag of the base effect |
| sample | order | none | Number of the reading, one in each second |
| current_value | float | points | What GetActorValue returns |
| temporary_modifier | float | points | GetActorValueModifier with the filter 2 |
| damage | float | points | What GetActorValueDamage returns |

## Expected

The value starts at 20. With Recover: 22, or 18 with Detrimental, for ten readings, then 20 again. Without Recover: 2 points more or less at each reading, until 40 or 0 after ten seconds, and no change after that. Whether the first reading already shows a change tells when the first second counts.

## Proved wrong by

A change that Recover does not undo, or an effect without Recover that is applied once and not in each second.

## Result

Not run yet.
