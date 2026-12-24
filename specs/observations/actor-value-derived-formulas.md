---
id: actor-value-derived-formulas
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

# Observation: the formulas of the derived values and the skills

## Question

How do health, carry weight, action points, critical chance, melee damage, the resistances to poison and radiation and the skills depend on the statistics, the level and Luck?

## Hypothesis

Each is a base plus a factor times the statistic. Health adds the level times a factor. A skill adds half of Luck, rounded up, and a bonus when it is tagged.

## Tried above

- rung 1: the page on settings names the settings that take part, one base and one factor per value. The pages with the formulas are not saved.

## Inputs

The original game with xNVSE and a plugin of this project's own, a new game with no perk, no trait and no item worn, level 1, with the default settings. One script of the plugin does all readings and writes a line for each. It sets one statistic at a time to 1 to 10 with the others at 5, and reads the base value of the values that the list of statistics connects with it (at most five). Then it sets the level to 1, 2, 10 and 30 and reads health. Then it changes Luck from 1 to 10 and reads Guns, tagged and not tagged. Last it reads the settings named in the spec once.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| statistic | enum | none | Number of the statistic that is changed |
| statistic_value | int | points | Its value |
| level | int | none | Level of the player |
| tagged | bool | none | Whether the skill is tagged |
| derived_value | enum | none | Number of the value that is read |
| base_value | float | points | What GetBaseActorValue returns |
| setting_value | float | none | One row for each setting read |

## Expected

Equal steps for every step of a statistic, and steps that equal the factor in the setting. For Luck in a skill the steps are 0 and 1 in turn when the factor is 0.5.

## Proved wrong by

Steps that are not equal, apart from Luck in a skill, or a base value that the settings do not give.

## Result

Not run yet.
