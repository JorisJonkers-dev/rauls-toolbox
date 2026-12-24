---
id: dialogue-condition-groups
spec: dialogue/conditions-and-topics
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

# Observation: how AND and OR are grouped

## Question

How does the game read a list of conditions in which AND and OR are mixed, an empty list, and a condition on a reference that does not exist?

## Hypothesis

Neighbours joined by OR are one group, and the groups are joined by AND, wherever the group stands. An empty list holds. A missing reference gives the result 0.

## Tried above

- rung 1: the tutorial on quests gives one example, a list that begins with an OR group. The page Category:Conditions is not saved.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own with one person. Use the condition lists of nine idle animations of the plugin, so that no conversation is needed: EvalConditionListFormOne reads a list at once. The conditions test the globals A, B, C and D for 1. The lists are: empty; A, B; A OR B; A OR B, C; A, B OR C; A OR B, C OR D; A OR B OR C, D; A, B OR C, D; and D OR as the only and last condition. Read each list for all sixteen settings of the four globals with one script that writes the results as bits. A tenth list tests GetDead on an empty named reference, once for equal to 0 and once for equal to 1.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| list | enum | none | Number of the list |
| result_bits | int | none | One bit for each of the sixteen settings, bit 0 for all globals 0 |
| missing_equal_0 | bool | none | Result of the condition on the missing reference, compared with 0 |
| missing_equal_1 | bool | none | The same, compared with 1 |

## Expected

The list A, B OR C gives true exactly where A is 1 and one of B and C is 1. The empty list is always true. The last list equals D.

## Proved wrong by

A setting with A 0, B 0 and C 1 in which the list A, B OR C holds. That would mean that the list is read from left to right.

## Result

Not run yet.
