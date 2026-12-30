---
id: armour-in-the-world
spec: records/what-is-seen
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: which model an armour and a weapon show where they lie

## Question

Which of its models does an armour show in the world, does it depend on whether the player is a man or a woman, and what is seen of one without a model for the world?

## Hypothesis

An armour shows `MOD2`, or `MOD4` when it has no `MOD2`, for every player. One with neither is not seen. A weapon shows `MOD4`, and else `MODL`.

## Tried above

- rung 1: the pages in [what-is-seen](../records/what-is-seen.md) name the models and do not say which one an armour shows.
- rung 2: the request [placed-kinds-and-models](placed-kinds-and-models.md) says from which model the editor makes the box of a record.

## Inputs

A test plugin made by code of this project, with four models made by code: a cube, a ball, a cone and a flat ring, each of another colour. It places these in one interior cell, a metre from each other, with no solid shape so that nothing falls:

| Reference | Type | `MODL` | `MOD2` | `MOD3` | `MOD4` |
| --- | --- | --- | --- | --- | --- |
| A1 | ARMO | cube | ball | cone | ring |
| A2 | ARMO | cube | none | cone | ring |
| A3 | ARMO | cube | none | cone | none |
| W1 | WEAP | cube | none | none | ring |
| W2 | WEAP | cube | none | none | none |

Enter the cell with a man and write down what is seen at each place. Change the player to a woman, leave the cell, enter it again and do the same. Then drop one of each from the inventory. The calibration is W2: it must show the cube.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| player | enum | none | Man or woman |
| reference | enum | none | A1, A2, A3, W1 or W2 |
| way | enum | none | Placed by the plugin, or dropped |
| seen | enum | none | Cube, ball, cone, ring or nothing |

## Expected

| Reference | Seen |
| --- | --- |
| A1 | ball |
| A2 | ring |
| A3 | nothing |
| W1 | ring |
| W2 | cube |

The same for a man and a woman, placed and dropped.

## Proved wrong by

Any other row. A ring at A1 for a woman alone means that the player decides.

## Result

Not run yet.
