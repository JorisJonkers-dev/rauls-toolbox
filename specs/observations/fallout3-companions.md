---
id: fallout3-companions
spec: fallout3/companions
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

# Observation: how many come along, and what happens when they fall

## Question

How many companions can follow the player in Fallout 3, do they stay dead, do they heal by themselves, and do they count as companions for the program?

## Hypothesis

One person and the dog at most; one who dies stays dead; the function for a companion says yes for each.

## Tried above

- rung 1: the pages on companions of the wikis for players refuse automated readers.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Karma set as each asks for it.

1. Ask two persons and the dog to come. How many follow? Read GetPlayerTeammate of each and GetPlayerTeammateCount.
2. Let a companion lose 80 percent of the health in a fight, end the fight, and read the health after 10, 30 and 60 seconds, once with and once without stimpaks in the inventory.
3. Let one die. Wait 7 days. Is he dead?
4. Hit a companion once with a weapon. Does he attack?
5. Change karma to the opposite rank. Does he leave within a day?
6. Tell one to wait and wait 1, 8 and 30 days. Is he there?
7. Count the rounds of the weapon that he came with before and after a fight.
8. Read the level of a companion at level 5 and at level 15 of the player.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | id | none | The step |
| followers | count | persons | How many follow |
| teammate | bool | none | What the function says |
| health_share | float | percent | Health in step 2 |
| alive | bool | none | Step 3 |
| left | bool | none | Steps 5 and 6 |
| rounds_used | count | rounds | Step 7 |
| level | int | none | Step 8 |

## Expected

Two follow at most, and the count of the function is the same.

## Proved wrong by

Two persons follow at once, or a dead companion stands up.

## Result

Not run yet.
