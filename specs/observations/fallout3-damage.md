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

In which order do skill, condition, critical damage, resistance and difficulty work on a hit in Fallout 3, and is there a lowest damage?

## Hypothesis

The damage is multiplied by 1 minus the resistance, cut at 85 percent, there is no other lowest damage, and the condition of weapon and armour works on a straight line from the settings without a part where it does nothing.

## Tried above

- rung 1: the page Weapon Damage Formula of the wiki of the editor of Fallout 3 refuses automated readers; other pages describe New Vegas.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Difficulty normal. A target with 1,000 health that does not move, at three steps of distance, critical chance forced to 0. A plain pistol of Small Guns; read the health of the target before and after one hit in the body.

1. Skill 0, 25, 50, 75 and 100 at full condition, target without armour.
2. Skill 100, condition 100, 75, 50, 25 and 10 percent.
3. Skill 100, full condition, resistance of the target forced to 0, 20, 50, 85, 95 and -50.
4. The same with an armour on the target at 100, 75, 50, 25 and 0 percent of its condition; read its resistance each time.
5. A weapon with skill number 33: Big Guns 0 and 100 with Small Guns at 50.
6. Critical chance forced to 100, resistance 0 and 50.
7. The five steps of difficulty, once as the one who hits and once as the one who is hit.
8. During V.A.T.S. let an enemy hit the player.
9. Reload the same weapon with Agility 1 and Agility 10 and count the frames.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | id | none | The step above |
| skill | int | points | The skill for the weapon |
| weapon_condition | float | percent | Condition of the weapon |
| armour_condition | float | percent | Condition of the armour |
| resistance | float | percent | Resistance of the target |
| damage | float | points | Health lost |
| reload_time | duration | seconds | Only step 9, on a machine of class A |

## Expected

In step 3 the damage at 85 and at 95 is the same, 15 percent of that at 0. In step 8 the damage is a tenth. In step 9 both times are equal.

## Proved wrong by

At resistance 85 more or less than 15 percent comes through, or at 60 percent of its condition an armour gives as much as at 100.

## Result

Not run yet.
