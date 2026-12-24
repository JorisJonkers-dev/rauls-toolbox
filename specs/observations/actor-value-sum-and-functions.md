---
id: actor-value-sum-and-functions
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

# Observation: what set, force, mod, damage and restore change

## Question

Which of the base value, the permanent modifier, the temporary modifier and the damage does each of the five script functions change, and is the current value their sum?

## Hypothesis

The current value is the sum of the four parts. Set changes the base, Force and Mod change the permanent modifier, damage and restore change the damage alone, and a restore stops at a damage of 0.

## Tried above

- rung 1: read the pages on the actor value functions of the GECK Wiki. They name the parts and the outcome, and do not say which part Force and Mod use.

## Inputs

The original game with xNVSE and JIP LN, a new game, god mode off, no item worn. Use Guns (41) of the player. In the console, read the base value, the current value, the permanent modifier (GetActorValueModifier with 1), the temporary modifier (with 2) and the damage before the first step and after each step. Steps: set the base to 40; damage by 10; restore by 25; mod by 5; force to 60; mod by -3; force to 20; set the base to 50.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | order | none | Number of the step, 0 for the start |
| base_value | float | points | What GetBaseActorValue returns |
| current_value | float | points | What GetActorValue returns |
| permanent_modifier | float | points | GetActorValueModifier with the filter 1 |
| temporary_modifier | float | points | GetActorValueModifier with the filter 2 |
| damage | float | points | What GetActorValueDamage returns |

## Expected

In every row the current value equals base plus permanent plus temporary minus damage. After the third step the damage is 0 and the value is 40.

## Proved wrong by

A row in which the sum is off by more than 0.01, or a Force after which the permanent modifier has not changed.

## Result

Not run yet.
