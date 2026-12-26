---
id: fallout3-actor-values
spec: fallout3/actor-values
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

# Observation: how the values of a person follow from the attributes

## Question

Which health, action points, load, critical chance, resistances and skills does Fallout 3 give for a given set of attributes and a level, for the player and for another person?

## Hypothesis

The player has 100 + 20 x Endurance + 10 x (level - 1) health, 65 + 2 x Agility action points and 150 + 10 x Strength pounds of load, and a skill is 2 + 2 x attribute + half of Luck, rounded up.

## Tried above

- rung 1: pages for players give these numbers for the player; no page gives the base of the load, and none gives the rule for others.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Start a new game, stand still outdoors.

1. Set all attributes to 5 and read health, action points, load, critical chance, both resistances and all 13 skills. Repeat with all at 1 and at 10, and with one attribute at 10 and the rest at 5, for each.
2. Raise the level to 5 and to 20 and read the health again.
3. Set Strength to 12 and to 0 and read it back, and read the load.
4. Pick three persons whose record says that health and skills are worked out from the class and the level, and three whose record says that they are not. Read their level, attributes, health and skills.
5. Force value 51 to 100 and value 44 to 100 and look whether anything on the screen changes.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| person | id | none | The player or the form of the person |
| attribute_set | id | none | Which of the sets |
| level | int | none | The level |
| actor_value | enum | none | The number of the value |
| value | float | points | What GetActorValue gives |
| screen_changed | bool | none | For step 5 |

## Expected

With all at 5 and level 1: 200 health, 75 action points, 200 pounds, 5 critical chance, Science 15.

## Proved wrong by

Any of these numbers differs, or the skills of another person do not follow the fields of the record that the format names for it.

## Result

Not run yet.
