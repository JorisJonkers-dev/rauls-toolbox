---
id: combat-threshold-and-resistance
spec: combat/hit-damage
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

# Observation: how threshold, resistance and the lowest damage work together

## Question

How much health does a hit take from a target with a known Damage Threshold and Damage Resistance?

## Hypothesis

The health is (damage - threshold) times (1 - resistance), with the resistance cut to fMaxArmorRating, and never less than the damage times fMinDamMultiplier. Nothing is rounded.

## Tried above

- rung 1: read the pages of the damage events of the 1111 plugin. They give the order in words; no page gives a worked example.

## Inputs

The original game with xNVSE, JIP LN and the 1111 plugin, a new game, normal difficulty, all perks removed. A gun in full condition whose critical factor is set to 0, so that no hit is critical. The target is a person without armour, kept in place, with a health of 10000. Force the threshold and the resistance of the target. For each pair of threshold (0, 5, 20, 200, -20) and resistance (0, 50, 85, 100, -50) shoot once at the torso and read the numbers in the event before the damage; read the health before and after. Set fMinDamMultiplier to 0.01 for the rows with a resistance of 85 and 100, so that the lowest damage does not hide the cut. Then repeat the pairs of 0 and 20 with three kinds of ammunition of the plugin: one that takes 30 off the threshold, one that takes 80 off the resistance, and one that doubles the damage. Read the two settings in each row.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| threshold | float | points | Forced Damage Threshold |
| resistance | float | percent | Forced Damage Resistance |
| ammo | enum | none | Plain, lower threshold, lower resistance or higher damage |
| base_damage | float | points | The base for the lowest damage |
| health_lost | float | points | Health before the shot minus health after it |
| pierced | bool | none | Whether the armour counts as pierced |
| min_factor | float | none | The setting fMinDamMultiplier |
| max_resistance | float | percent | The setting fMaxArmorRating |

## Expected

Every row agrees with the formula to 0.01. The rows with a threshold of 200 give the lowest damage, and so does a resistance of 100 when the setting is 100. A threshold of -20 gives the row of 0, and a resistance of -50 gives 1.5 times the damage. With the ammunition a threshold of 20 and a resistance of 50 count as 0.

## Proved wrong by

A row with a threshold of 20 and a resistance of 50 percent in which the health is half the damage minus 20, or one that is a whole number where the formula is not.

## Result

Not run yet.
