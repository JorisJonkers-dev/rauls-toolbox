---
id: combat-limb-damage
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

# Observation: the damage to a limb

## Question

How large is the damage to a limb next to the damage to health, and what does a limb factor of 0 or below do?

## Hypothesis

Limb damage is the damage after the armour times the limb factor of the weapon, before the difficulty. A factor of 0 or below counts as 1.

## Tried above

- rung 1: the page on weapons says that a factor of 0 or below falls back to a default and calls it unconfirmed; the pages of the damage events give the step and not the number.

## Inputs

The original game with xNVSE, JIP LN and the 1111 plugin, a new game, normal difficulty, all perks removed. A gun without critical hits, a target with a health of 10000. Set the limb factor of the weapon to -1, 0, 0.5, 1 and 2 with a script. For each, bring the health and the limbs of the target back to full, shoot the left arm once and the torso once, with a threshold of 0 and of 10. Read the damage to health and to the limb in the event before the damage, and the condition of the limb before and after. Repeat the factor of 1 at the lowest and the highest difficulty.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| limb_factor | float | none | Limb factor of the weapon |
| location | enum | none | Left arm or torso |
| threshold | float | points | Forced Damage Threshold |
| difficulty | enum | none | Number of the difficulty |
| health_damage | float | points | What GetHitHealthDamage returns |
| limb_damage | float | points | What GetHitLimbDamage returns |
| condition_lost | float | points | Condition of the limb before minus after |

## Expected

The limb damage divided by the health damage equals the factor at normal difficulty, and is 1 for -1 and 0. The difficulty changes the health damage alone.

## Proved wrong by

A limb damage of 0 at a factor of 0, or a limb damage that changes with the difficulty.

## Result

Not run yet.
