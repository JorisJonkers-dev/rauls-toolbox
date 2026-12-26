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

Every number that occurs in Fallout 3 stands for the function with the same number in New Vegas, and the number of a call is the number of the same function in a condition plus one offset. The offset is the same for every function and for both games; it may be 0.

## Tried above

- rung 1: the lists of functions of both editors are not saved and refuse automated readers.

## Inputs

The player's own `Fallout3.esm` and the five add-ons, and beside them `FalloutNV.esm` and its add-ons, read as data with the project's reader of plugins. No text of a record is written down. Walk the compiled part (SCDA) of every script record, stage, line and package with the reader of the project, and count each number of a call. For a number whose name the project does not know, write down only the number. A function whose name stands in a condition (CTDA) of the same file is the check: for GetStage, GetItemCount and GetDistance write down both numbers and their difference. For the five variables of the clock (GameYear, GameMonth, GameDay, GameHour and Timescale) count the scripts that set them, and write down each number that they are set to. No script and no name of a script is written down.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | Fallout 3 or New Vegas |
| function_number | int | none | The number in the compiled script |
| calls | count | calls | How often it occurs |
| condition_number | int | none | The number of the same function in a condition, where it has one |
| offset | int | none | The first number minus the second |
| clock_variable | enum | none | One of the five variables of the clock |
| set_to | float | as the variable | The number that a script gives it |
| scripts_setting | count | scripts | How many different scripts give it that number |

## Expected

Every number of Fallout 3 stands in New Vegas for the same function, also when no script of New Vegas uses it, and the offset is one number for all functions of both games.

## Proved wrong by

A number of Fallout 3 stands in New Vegas for another function or for none, or the offset is not the same for the three functions, or not the same in both games.

## Result

Not run yet.
