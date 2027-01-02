---
id: place-discovery-distance
spec: world/places
rung: 3
status: open
requested-by: porter
date: 2027-01-02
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

# Observation: how near a player must come to find a place

## Question

How near must a player come to a mark of each size for the place to be found, and is the size the radius of the record of the mark?

## Hypothesis

As claims C4 to C7 of the spec say: the size of a place is the radius of its mark, rounded up to the smallest named size, and a mark without a radius is small; a player finds a small place within 1024 units, a place of the middle size within 4096 units, and a large place within 16384 units.

## Tried above

- rung 1: no saved page gives a number for how near a player must come, for any size of mark; the manual says that the map of the world shows a mark for each place that was found ([wrist-computer](../menus/wrist-computer.md) C25), and the page of the discovery handler says that the game reports a location just discovered with its map marker reference ([jip-scripts-and-events](../script/jip-scripts-and-events.md) C18), without a distance.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN. No other mod. A plugin of this project places four marks on flat ground in a worldspace of its own, in a row far apart from each other and from everything else, with room to walk towards each from two sides: one with a radius of 512 units, one with 2048 units, one with 8192 units, and one without the subrecord of the radius. The positions of the marks stand in the plugin and are known. JIP LN reports each discovery with the map marker reference of the place, and the capture plugin records the position of the player at that moment. For each mark, with a character who has not found the place yet: walk towards the mark in a straight line over the flat ground, from two opposite sides, and let the capture record the position at the report. Run the whole thing three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| mark | id | none | Which mark of the plugin of the project, by its editor id |
| radius | float | units | The radius in the record of the mark; the mark without the subrecord has none |
| size | enum | none | small, middle, large — the named size that the hypothesis gives the mark |
| side | enum | none | west, east — the side from which the player walked towards the mark |
| found_at | float | units | The distance from the mark when the place was first reported found |

## Expected

The mark of 512 units and the mark without a radius are found at 1024 units, the mark of 2048 units at 4096 units, and the mark of 8192 units at 16384 units, from both sides.

## Proved wrong by

A mark found at another distance than its named size gives, a mark without a radius not found at 1024 units, or a different distance from the two sides.

## Result
