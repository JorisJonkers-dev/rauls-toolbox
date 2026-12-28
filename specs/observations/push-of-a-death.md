---
id: push-of-a-death
spec: nif/joints
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: how hard a death pushes a body

## Question

How fast is the body of somebody of 80 kilograms right after a weapon has killed them, and does it grow with the damage or with the kill impulse of the weapon?

## Hypothesis

The original throws a body further than the bullet or the blow could: the push grows with the damage and lies between the settings fDeathForceForceMin and fDeathForceForceMax.

## Tried above

- rung 1: a search finds pages of the GECK wiki for the settings fDeathForceForceMin and fDeathForceForceMax, and the pages refuse automated readers. By the lines that the search shows, they bound the force on somebody who dies, and high numbers let enemies fly. The kill impulse of a weapon is [jip-weapons](../script/jip-weapons.md) C3, without a unit.
- rung 2: counted on 2026-12-28 over the main files of Tale of Two Wastelands, numbers only. FalloutNV.esm sets fDeathForceDamageMin to 0.1, fDeathForceDamageMax to 40, fDeathForceForceMin to 20 and fDeathForceForceMax to 60. Of its 225 weapons with a full record 158 have a kill impulse of 0, and the others have 5 to 60, most of them 9 to 30. The highest one of any weapon in six main files is 100. That fits the hypothesis: the damage leads from 20 to 60, and a kill impulse stands for itself. No file says the unit, so how fast a body gets by it stays open.

## Inputs

The original with the script extender and JIP LN, and a plugin of the project: an empty room of 4,000 units with a flat floor, a person of 100 health who faces the player at 500 units, and three weapons whose damage is 100, 200 and 400 and whose kill impulse is 0. The same with a kill impulse of 50 and of 200. Kill with one hit in the chest. Write the place of the body's hip in every frame of the first half second, and five seconds later. Run each three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| speed | float | units in a second | How fast the hip is over the first tenth of a second |
| far | float | units | How far the body lies from where the person stood |
| damage | int | none | The damage of the weapon |
| impulse | float | as the setting | Its kill impulse |

## Expected

The speed grows with the damage at a kill impulse of 0, and stops growing at one number.

## Proved wrong by

The speed is the same for all three damages at a kill impulse of 0.

## Result

Not run yet.
