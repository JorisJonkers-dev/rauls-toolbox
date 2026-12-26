---
id: fallout3-damage
spec: fallout3/damage-and-condition
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: how much a hit does in Fallout 3

## Question

In which order do skill, condition, critical damage, resistance and difficulty work on a hit in Fallout 3, is there a lowest damage, and do Strength and the setting for critical hits in bad condition have an effect?

## Hypothesis

The damage is multiplied by 1 minus the resistance, cut at 85 percent, there is no other lowest damage, and the condition of weapon and armour works on a straight line from the settings without a part where it does nothing.

## Tried above

- rung 1: the page Weapon Damage Formula of the wiki of the editor of Fallout 3 refuses automated readers; other pages describe New Vegas.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Unless a step says otherwise: difficulty normal, the player shoots, Strength and Agility 5, critical chance forced to 0, no V.A.T.S., 5 metres, a plain pistol of Small Guns at full condition with skill 100, and a target with 1,000 health and no armour that does not move. Read the health of the target before and after one hit in the body. One row for each hit.

1. Skill 0, 25, 50, 75 and 100.
2. Condition 100, 75, 50, 25 and 10 percent.
3. Resistance of the target forced to 0, 20, 50, 85, 95 and -50.
4. An armour on the target at 100, 75, 60, 50, 30, 25 and 0 percent of its condition; read its resistance each time. The same with an armour of New Vegas in New Vegas.
5. A weapon with skill number 33: Big Guns 0 and 100 with Small Guns at 50. In New Vegas the same with a weapon of a plugin of our own that names skill 33, and value 41 at 50.
6. Critical chance forced to 100, resistance 0 and 50.
7. The five steps of difficulty: first the player shoots the target, then an enemy with the same pistol, skill and condition shoots the player.
8. An enemy hits the player, once in plain play and once while an attack of V.A.T.S. runs.
9. Distance 5, 15 and 30 metres, with skill 10 and 90, and at full condition and at a tenth of it: 20 shots each at a wall, and the width of the holes.
10. Critical chance as shipped, Luck 10: the share of critical hits in 100 hits at full condition and at a tenth of it. The same with the setting fWeaponConditionCriticalChanceMult at 0.
11. Strength 1 and 10 with the same rifle: width of the holes of 20 shots, and damage.
12. Reload the same weapon with Agility 1 and Agility 10 and count the frames.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | id | none | The step above |
| game | enum | none | Fallout 3, or New Vegas in steps 4 and 5 |
| weapon_skill | enum | none | The number of the skill that the weapon names |
| skill | int | points | That skill of the one who hits |
| strength | int | points | Strength of the one who hits |
| agility | int | points | Agility of the one who hits |
| side | enum | none | The player hits, or the player is hit |
| difficulty | order | none | 1 very easy to 5 very hard |
| vats | bool | none | Whether an attack of V.A.T.S. runs |
| distance | float | metres | Between the two |
| weapon_condition | float | percent | Condition of the weapon |
| armour_condition | float | percent | Condition of the armour |
| resistance | float | percent | Resistance of the one who is hit |
| critical_setting | float | none | The setting of step 10 |
| critical | bool | none | Whether the hit was critical |
| damage | float | points | Health lost |
| spread | float | metres | Width of the holes in steps 9 and 11 |
| reload_time | duration | seconds | Only step 12, on a machine of class A |

## Expected

In step 3 the damage at 85 and at 95 is the same, 15 percent of that at 0. In step 7 a shot of the player does at very hard a quarter of what it does at very easy, and a shot at the player four times as much. In step 8 the damage during V.A.T.S. is a tenth. In step 10 the share falls with the condition, and with the setting at 0 it does not. In step 12 both times are equal.

## Proved wrong by

At resistance 85 more or less than 15 percent comes through; at 60 percent of its condition an armour of Fallout 3 gives as much as at 100; one of the two ratios of step 7 is another; or the share of step 10 falls with the setting at 0 too.

## Result

Not run yet.
