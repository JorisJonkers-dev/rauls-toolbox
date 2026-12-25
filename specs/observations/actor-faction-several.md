---
id: actor-faction-several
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

# Observation: which relation counts when there are several, or none

## Question

What are two people to each other who share a faction, who have no faction, or between whom several relations hold? Do the relations of races count?

## Hypothesis

Without a relation they are neutral, also inside one faction. With several, an enemy counts before an ally and an ally before a friend. Races count in the same way.

## Tried above

- rung 1: the record pages give the relations of factions and races, and a page on scripts shows that each way is set on its own. No page says how several are joined.

## Inputs

The original game with xNVSE and two people made for the test as in the request on hostility, the first with the aggression 1 for the pairs with an enemy, and a third with the number 1 or 2 for helping. Pairs of relations from the first to the second: none; one shared faction without a relation to itself; one shared faction that is its own ally; enemy and ally; enemy and friend; ally and friend; enemy in the second faction of the list instead of the first; enemy from the race alone; enemy one way only. Read the relation by the function of the game and note whether they fight and whether the third helps.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | enum | none | One of the nine pairs |
| relation_read | enum | none | What the function for the reaction gives |
| attacked | bool | none | Whether the first begins a fight |
| helped | bool | none | Whether the third helps |
| order_in_list | order | none | Order of the factions in the base record |

## Expected

The order in the list changes nothing, and each pair with an enemy gives a fight.

## Proved wrong by

A pair with an enemy and an ally in which nobody attacks, or a result that changes with the order.

## Result

Not run yet.
