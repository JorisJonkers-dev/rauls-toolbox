---
id: script-empty-parameter-list
spec: script/bytecode
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: when a call has a list of parameters with nothing in it

## Question

A compiled call can have no list of parameters, or a list with a count of 0. Which of the two does a call have whose text gives no parameter?

## Hypothesis

The function decides: one that can take a parameter always has the list, and one that takes none never has it.

## Tried above

- rung 1: no page that was read describes the compiled form of a call.

## Inputs

The plugins of a player who has both games, read as data with `nvdata-esm` (`visit_units`) and `nvdata-script` (`decode`): every script, quest stage, line and package that has compiled bytes and a text, 14,511 in New Vegas and 11,840 in Fallout 3. No text of a script and no name out of a plugin is written down. For every call count whether it has no list, an empty one or a full one, for each number of a function.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| no_list | count | calls | Calls without a list |
| empty_list | count | calls | Calls with a count of 0 |
| full_list | count | calls | Calls with parameters |

## Expected

No function has calls of the first kind and of one of the others.

## Proved wrong by

One function that has both.

## Result

Supported. Of the 391 numbers that are called, 122 never have a list and 269 always have one, in 107,331 calls, and none has both. 13,515 calls have an empty list; they are of 25 functions. 4 of these have an empty list in every call, so they can take a parameter that no script gives: `GetPlayerControlsDisabled` (0x1062), `RemoveMe` (0x10A5) and two more. What it can be is not shown.
