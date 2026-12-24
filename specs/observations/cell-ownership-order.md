---
id: cell-ownership-order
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

# Observation: which owner of a thing counts

## Question

When a reference, the container around it and the cell name different owners, which one decides whether taking is a theft?

## Hypothesis

The owner of the item, then that of the container or the reference, then that of the cell. For a faction, the rank of the player has to reach the rank that is asked.

## Tried above

- rung 1: read the pages of the functions on owners. They return each owner and give no order.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own. A cell of a faction A. The player is a member of a faction B with the rank 1. On the floor are items: without an owner; owned by B; owned by B from rank 2 on; owned by the base form of the player. In one container without an owner and one owned by B there are two items each: without an owner, and owned by A. Read IsCrimeOrEnemy for each reference and the colour of the prompt. Then make the player a member of A and repeat. Repeat in a cell without an owner.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| cell_owner | enum | none | None, A, or A with the player as a member |
| container | enum | none | None, without an owner, or owned by B |
| item_owner | enum | none | None, A, B, B from rank 2 on, or the player |
| is_crime | bool | none | What IsCrimeOrEnemy returned, or the colour for an item in a container |

## Expected

In the cell of A, for the items on the floor: a theft for the item without an owner and the one from rank 2 on, no theft for the item of B and that of the player. In the container without an owner, as in the container of B: a theft for the item of A. The item without an owner is a theft in the first container, which has the owner of the cell, and none in the second. As a member of A nothing is a theft but the item from rank 2 on. In the cell without an owner the item without an owner and the first container's are free, and the rest is as in the cell of A.

## Proved wrong by

An item owned by the player in the cell of A that counts as a theft.

## Result

Not run yet.
