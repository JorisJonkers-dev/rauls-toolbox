---
id: fallout3-function-list
spec: fallout3/script-functions
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-26
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: counts-of-compiled-scripts
runs: 2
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

Supported. The compiled scripts of Fallout 3 call 291 different numbers in 39,556 calls, and those of New Vegas 355 in 67,775. 255 numbers are called in both games, and each stands for the same function. 36 numbers are called in Fallout 3 only; those of them that a condition can name have the name there that the page on conditions gives the number. The offset is 0x1000 for every function that a condition can name and a script calls: 92 in Fallout 3 and 114 in New Vegas, GetStage (0x103A), GetItemCount (0x102F) and GetDistance (0x1001) among them. The numbers are in [game-function-numbers](game-function-numbers.md).

The variables of the clock are set by scripts in both games; Timescale is set by none. In Fallout 3 the year is set to 2268, 2274 and 2277, by one script each, the month to 1 (3 scripts), 6 and 7 (1 and 2), the day to 3, 13 and 17, and the hour to five different numbers; a few more scripts calculate the month or the day. In New Vegas 9 scripts calculate the year.
