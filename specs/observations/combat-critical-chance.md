---
id: combat-critical-chance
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

# Observation: the critical chance of a single shot

## Question

What is the critical chance of a hit, given Luck, the critical chance of the attacker, the factor of the weapon, its fire rate and a sneak attack?

## Hypothesis

The chance is the Critical Chance of the attacker times the factor of the weapon, divided by the fire rate for an automatic weapon. A sneak attack multiplies it by fCombatSneakAttackBonusMult; only the player does one, and only while crouching. A result above 100 counts as 100.

## Tried above

- rung 1: the pages name what takes part and that the sneak factor is the last; the page with the formula is not saved.

## Inputs

The original game with xNVSE, JIP LN and the 1111 plugin, a new game, normal difficulty, all perks removed. Read the chance in the event of the critical chance, so that one shot gives one reading and nobody has to count critical hits. Start from Luck 5, a weapon factor of 1, a single-shot gun and a hit in the open. Change one thing at a time and fire once: Luck 1 and 10; a weapon factor of 0, 2, 5 and 100; an automatic gun with the factor 1; a sneak attack; a sneak attack with the factor 0; an attack while standing on a target that has not noticed the player. Last, let another person who crouches and whom nobody has noticed fire once at a third person. Read the Critical Chance of the player and the settings fAVDCritLuckBase, fAVDCritLuckMult and fCombatSneakAttackBonusMult each time.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| luck | int | points | Luck of the player |
| critical_chance_value | float | percent | The actor value Critical Chance |
| weapon_factor | float | none | Critical factor of the weapon |
| fire_rate | float | shots per second | Fire rate of the weapon |
| automatic | bool | none | Whether the weapon is automatic |
| attacker | enum | none | The player or another person |
| crouching | bool | none | Whether the attacker crouches |
| noticed | bool | none | Whether the target has noticed the attacker |
| sneak_attack | bool | none | Whether the event calls the hit a sneak attack |
| chance | float | percent | The chance in the event |

## Expected

The chance equals the product in every row, cut to 100 where the product is larger, and is 0 for a factor of 0 in a sneak attack too. The shot while standing and the shot of the other person are no sneak attacks and have the chance of an ordinary shot.

## Proved wrong by

A row that is off by more than 0.1 while the product is below 100, or a chance above 0 with a factor of 0. A shot of the other person with the factor of a sneak attack means that the rule holds for everybody.

## Result

Not run yet.
