---
id: combat-skill-and-condition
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

# Observation: what skill and condition do to the damage of a weapon

## Question

How do the skill of the attacker and the condition of the weapon change the damage, and do the settings with Cond in their name take part?

## Hypothesis

The factor of the skill is a line through fDamageSkillBase and fDamageSkillMult. The factor of the condition is 1 from 75 percent up and is lower by 0.67 times the distance to 0.75 below that. The settings with Cond do nothing.

## Tried above

- rung 1: the page on settings names the settings without a formula; the page of the function SetConditionDamagePenalty gives the factor of the condition and says that no setting changes it.

## Inputs

The original game with xNVSE, JIP LN and the 1111 plugin, a new game, normal difficulty, all perks removed. One gun and one melee weapon. Read GetCalculatedWeaponDamage of the weapon in the inventory of the player for the skills 0, 25, 50, 75 and 100 in full condition, and then at a skill of 100 for the conditions 1, 0.8, 0.75, 0.7, 0.5, 0.25 and 0.01. Then double fDamageGunWeapCondMult and fDamageMeleeWeapCondMult and repeat the readings at 0.5. Read the settings once. At the skill 50 and the condition 0.5 also shoot a target without armour and compare the health that is lost.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| weapon_kind | enum | none | Gun or melee weapon |
| skill | float | points | The forced skill |
| condition | float | none | Condition of the weapon from 0 to 1 |
| cond_setting | float | none | Value of the setting with Cond at that moment |
| damage | float | points | What GetCalculatedWeaponDamage returns |
| health_lost | float | points | Health lost by a real shot, 0 when none was fired |

## Expected

The damage over the skill is a straight line. At 0.5 the damage is 0.8325 times that of the full condition, and doubling the settings changes nothing.

## Proved wrong by

A curve that is not straight, a change above 0.75, or a change of the damage after the settings are doubled.

## Result

Not run yet.
