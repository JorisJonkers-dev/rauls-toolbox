---
id: actor-value-carry-limit
spec: actors/actor-values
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

# Observation: the load at which the player cannot run any more

## Question

At which ratio of load to carry weight does the player become over-encumbered?

## Hypothesis

The player is over-encumbered as soon as the load is greater than the carry weight.

## Tried above

- rung 1: the list of statistics says greater than the carry weight; the page of GetEncumbranceRate says above 100.66 percent.

## Inputs

The original game with xNVSE and the plugin that adds GetEncumbranceRate and GetIsPlayerOverencumbered, a new game, god mode off, no perk that changes a weight. Force the carry weight of the player to 100, 200 and 300 in turn. Set the weight of one light object with a script so that the load can be moved in steps of 0.1. Take the load from 0.2 below the carry weight to 1 percent above it, so to 101, 202 and 303. At each step read Inventory Weight first and then both functions.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| carry_weight | float | units | The forced carry weight |
| load | float | units | Inventory Weight |
| encumbrance_rate | float | percent | What GetEncumbranceRate returns |
| over_encumbered | bool | none | What GetIsPlayerOverencumbered returns |

## Expected

The answer turns to true at the first step above 100 percent, at each of the three carry weights.

## Proved wrong by

The answer stays false at 100.3 percent. The step at which it turns, at three carry weights, then shows whether the bound is a ratio or a fixed number of units.

## Result

Not run yet.
