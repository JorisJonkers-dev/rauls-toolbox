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
4. Hit a companion once with a weapon, by a shot that was meant for an enemy. Does he attack within 30 seconds? The same with a peaceful person who is no companion.
5. Change karma to the opposite rank. Does he leave within a day?
6. Tell one to wait and wait 1, 8 and 30 days. Is he there?
7. In New Vegas make a person of a plugin of our own a companion by the command alone, without lines for the wheel. Does the wheel open for him?
8. Count the rounds of the weapon that he came with before and after a fight.
9. Read the level of a companion at level 5 and at level 15 of the player.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | id | none | The step |
| game | enum | none | Fallout 3, or New Vegas in step 7 |
| who | enum | none | Whom the row is about: first person, second person, dog, or a person who is no companion |
| persons_following | count | persons | How many persons follow |
| dog_follows | bool | none | Whether the dog follows too |
| teammate_count | count | none | What GetPlayerTeammateCount says |
| teammate | bool | none | What the function says |
| seconds_after_fight | duration | seconds | Step 2 |
| stimpaks_carried | count | none | What he had in step 2 |
| health_share | float | percent | Health in step 2 |
| attacked | bool | none | Step 4 |
| alive | bool | none | Step 3 |
| days_waited | int | days | Steps 3 and 6 |
| left | bool | none | Steps 5 and 6 |
| wheel_opens | bool | none | Step 7 |
| rounds_used | count | rounds | Step 8 |
| player_level | int | none | Step 9 |
| level | int | none | Level of the companion in step 9 |

## Expected

One person and the dog follow, and the second person refuses or takes the place of the first. The function says yes for the person and for the dog, and its count is 2. A dead companion stays dead, and one who is hit by accident does not attack.

## Proved wrong by

Two persons follow at once, or the dog and a person cannot come along together, or a dead companion stands up, or one who was hit once by accident attacks.

## Result

Not run yet.
