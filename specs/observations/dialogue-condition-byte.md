---
id: dialogue-condition-byte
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

# Observation: where a condition stores its comparison

## Question

Which bits of the first byte of a condition hold the kind of the comparison?

## Hypothesis

The top three. The number that they give is the one that the script function returns: 0x00 equal (0), 0x20 not equal (1), 0x40 greater (2), 0x60 greater or equal (3), 0x80 less (4), 0xA0 less or equal (5).

## Tried above

- rung 1: the description of the record prints values of two bytes for a field of one byte; the page of GetConditionFormOneInt gives the numbers 0 to 5.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own with one person. An idle animation of the plugin has six conditions that test the global A for 1. The plugin is written so that their first bytes are 0x00, 0x20, 0x40, 0x60, 0x80 and 0xA0, and nothing else differs. Read the kind of comparison of each with GetConditionFormOneInt and the value 4. Six more idle animations have one of the six conditions each: read EvalConditionListFormOne of each with A at 0, 1 and 2.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| first_byte | int | none | The byte in the plugin |
| comparison | int | none | What GetConditionFormOneInt returns |
| holds_at_0 | bool | none | Whether the list holds with A at 0 |
| holds_at_1 | bool | none | The same with A at 1 |
| holds_at_2 | bool | none | The same with A at 2 |

## Expected

The comparisons are 0 to 5 in the order of the bytes. The list with 0x40 holds at 2 alone, and the one with 0x80 at 0 alone.

## Proved wrong by

The same comparison for all six bytes, or another order.

## Result

Not run yet.
