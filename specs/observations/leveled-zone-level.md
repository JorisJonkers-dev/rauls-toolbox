---
id: leveled-zone-level
spec: inventory/leveled-lists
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

# Observation: which level a list uses in a zone

## Question

Which level counts for actors, for items in containers and for items that a script adds, with and without an encounter zone, and by how much does a difficulty move it?

## Hypothesis

Actors and containers use the level of the zone, scripts that of the player. The level of the zone is that of the player at the first entry, but at least its lowest level; outside a zone the level of the player counts. Easy draws from all levels up to that of the zone; medium, hard and boss multiply the level of the zone, each by more than the one before. The mark on matching the player takes the lowest level away.

## Tried above

- rung 1: the tutorial on enemies says that the zone decides for actors and gives no numbers for the difficulties.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own. Lists of creatures, and lists of items, have one entry for each level from 1 to 40, so that the entry shows the level. The lists do not have the mark 1. Four interior cells: no zone; a zone with a lowest level of 10; the same with the mark on matching the player; a second one with a lowest level of 10 for the visit at a later level. Each cell holds one marker without a difficulty and 20 markers for each of the four difficulties, a container with the item list, and a script that adds the item list to the player. Enter all but the last with a player of level 4. Then set the player to level 30, enter the last and go back into the second. Read GetZoneLevel in each. A script counts the levels of the creatures, so that nothing is counted by hand.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| cell | enum | none | Number of the cell |
| player_level | int | none | Level of the player when entering |
| zone_level | int | none | What GetZoneLevel returns |
| source | enum | none | Marker, container or script |
| difficulty | enum | none | Difficulty of the marker, 0 for none |
| level_lowest | int | none | The lowest level that was given |
| level_highest | int | none | The highest level that was given |

## Expected

With a player of level 4, for the marker without a difficulty and for the container: 4 without a zone, 10 in the zone, 4 in the zone with the mark. The script gives 4 in every cell. Easy gives levels from 1 to 10 in the zone; medium, hard and boss give one level each, in rising order. At the second visit with level 30 the second cell still gives 10; the last cell gives 30.

## Proved wrong by

A container in the zone that gives the entry of level 4 while the markers give 10, or a zone whose level has changed at the second visit.

## Result

Not run yet.
