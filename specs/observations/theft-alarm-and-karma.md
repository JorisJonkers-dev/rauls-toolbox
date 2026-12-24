---
id: theft-alarm-and-karma
spec: world/time-and-cell-reset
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

# Observation: what a theft does to the owner and to the karma

## Question

When the player takes an item of somebody else, when is the owner alarmed, when does the player lose karma, and how much?

## Hypothesis

The owner is alarmed when he detects the player, and then no karma is lost. When he does not, the player loses karma, and the owner stays calm.

## Tried above

- rung 1: the page of SendStealingAlarm says what the function does as if an item had been stolen; the page of an event says that a theft causes a loss of karma. Neither describes a theft that is seen.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own. A cell with one person who owns two items on the floor, one of the value 1 and one of the value 500, and a door to a second room. Load the same save before each theft. Take each item once while the person looks at the player and once while he stands in the second room. Then take the item of the value 1 unseen twice in a row. Read the karma of the player before and after, GetDetected of the person for the player, and whether the person turns to the player, speaks or attacks.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| item_value | int | caps | Value of the item |
| detected | bool | none | Whether the person detects the player |
| karma_lost | float | points | Karma before minus karma after |
| alarmed | bool | none | Whether the person reacts to the theft |

## Expected

Seen: alarmed, and no karma lost. Unseen: not alarmed, and karma lost, the same for both items and for each theft.

## Proved wrong by

A theft that is seen and costs karma, or a loss that depends on the value of the item.

## Result

Not run yet.
