---
id: fallout3-function-list
spec: fallout3/script-functions
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: which functions the scripts of Fallout 3 call

## Question

Which function numbers occur in the compiled scripts of the files of Fallout 3, how often, and which of them does no compiled script of New Vegas use?

## Hypothesis

Every number that occurs in Fallout 3 stands for the function with the same number in New Vegas, and a function that a condition can name has the same place in the list of functions as in a condition.

## Tried above

- rung 1: the lists of functions of both editors are not saved and refuse automated readers.

## Inputs

The player's own `Fallout3.esm` and the five add-ons, and beside them `FalloutNV.esm` and its add-ons, read as data with the project's reader of plugins. No text of a record is written down. Walk the compiled part (SCDA) of every script record, stage, line and package with the reader of the project, and count each number of a call. For a number whose name the project does not know, write down only the number. A function whose name stands in a condition (CTDA) of the same file is the check: for GetStage, GetItemCount and GetDistance compare the number in the condition with that in compiled scripts. No script and no name of a script is written down.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | Fallout 3 or New Vegas |
| function_number | int | none | The number in the compiled script |
| calls | count | calls | How often it occurs |
| condition_number | int | none | The number of the same function in a condition, where it has one |

## Expected

The numbers of Fallout 3 are a part of those of New Vegas, and each differs from the number in a condition by the same amount.

## Proved wrong by

A number occurs only in Fallout 3, or the difference between the two numbers is not the same for the three functions.

## Result

Not run yet.
