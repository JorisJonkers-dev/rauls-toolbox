---
id: cell-reset-contents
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

# Observation: what the reset of a cell restores

## Question

Which changes to an interior cell are undone when it is reset, and what happens to the things that the player left in it?

## Hypothesis

Objects, doors, locks and placed items from the plugins go back to their first state. Containers without the mark respawns keep their contents. A dead actor without the mark is gone, and so is a persistent one from another cell. Things of the player are gone from the floor and from containers with the mark.

## Tried above

- rung 1: read the pages on expired cells, on containers and on vendors. None lists what is restored.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own. One interior cell with: two containers that hold one item each, with and without the mark; an item on the floor; a movable object; an unlocked door that is locked in the plugin; an activator that a script disabled; two actors, with and without the mark respawn; and a persistent actor who comes from another cell. The player takes the items, puts one item of his own into each container and one on the floor, moves the object, unlocks the door, and kills all three actors. A script writes the state of each as a line. Go to a far exterior cell, wait 73 hours, come back, and write the lines again. Repeat with ResetInterior in place of the wait.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| way | enum | none | Time or script |
| object | enum | none | Number of the object |
| state_before | int | none | State when leaving |
| state_after | int | none | State after the reset |
| items_own | count | none | Number of items of the player found in or at the object |

## Expected

Container with the mark: the item of the plugin is back, that of the player is gone. Container without: only the item of the player. The object, the door, the item on the floor and the activator are as in the plugin. The actor with the mark lives after the wait, and is dead after ResetInterior. The actor without the mark and the persistent one stay dead, and their bodies are gone.

## Proved wrong by

An item of the player that lies on the floor after the reset, or a container without the mark that is filled again.

## Result

Not run yet.
