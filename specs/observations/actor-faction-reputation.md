---
id: actor-faction-reputation
spec: actors/factions
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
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

# Observation: the steps of fame and infamy and what follows from them

## Question

At which values of fame and infamy does the title change, what is the number in the record, and at which point do members attack the player?

## Hypothesis

The number is the highest value of each part. The steps are fixed shares of it, the same for all reputations. At the worst titles the faction has the mark enemy of the player.

## Tried above

- rung 1: a page on a plugin says that both parts are shown as a share of the highest value. The pages Reputation and GetReputationThreshold are not saved.

## Inputs

The original game with xNVSE, a new game, and three reputations of the game with different numbers in the record. For each: raise infamy from 0 by single points with fame at 0, note the value, the share and the step after each point until the value stops, and the value at which the title changes. The same for fame, and for infamy with fame at its highest. At each title, stand in sight of a member with the aggression 1 for 30 seconds and read the marks of the faction. No title is written down, only its number.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| record_number | float | points | Number in the record of the reputation |
| fame | float | points | Fame |
| infamy | float | points | Infamy |
| share | float | percent | Share that the game gives |
| step | enum | none | Step that the condition for the threshold gives |
| title_changed | bool | none | Whether the box appeared |
| enemy_mark | bool | none | Whether the faction has the mark enemy of the player |
| attacked | bool | none | Whether the member attacks |

## Expected

The value stops at the number in the record, and the steps lie at the same shares for all three.

## Proved wrong by

Steps at different shares for two reputations, for instance at the same points although the numbers in their records differ.

## Result

Not run yet.
