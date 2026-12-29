---
id: script-message-values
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

# Observation: what stands behind the form of a message in a compiled script

## Question

What does a call of `ShowMessage` have behind its message, and how do the values of the message stand there?

## Hypothesis

Behind the block of parameters stand a 16-bit count, that many values with their letters, and a number of 32 bits (bytecode C9).

## Tried above

- rung 1: the page of the function is not saved. A page that uses it has one value behind the message (https://geckwiki.com/index.php?title=Adding_an_Options_Menu).

## Inputs

The plugins of a player who has both games, read as data with `nvdata-esm` (`visit_units`) and `nvdata-script` (`decode`): every script, quest stage, line and package that has compiled bytes and a text, 14,511 in New Vegas and 11,840 in Fallout 3. No text of a script and no name out of a plugin is written down. Take every call of the number 0x1059 ([game-function-numbers](game-function-numbers.md)). Read the form, the count, the values and the rest, and compare with how many names and how many numbers the text has behind the message. Do the same for the number 0x11B9, a function that shows a warning.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| values | count | values | How many values a call has |
| value_kind | enum | none | The letter of each value |
| last | int | none | The number at the end |
| behind | count | words | The names and the numbers that the text has behind the message |

## Expected

The three parts fill the call to its end in every case.

## Proved wrong by

A call with bytes left over, or with a count that is not the number of values in the text.

## Result

Supported. All 2,619 calls that can be paired with their text (1,711 in New Vegas and 908 in Fallout 3) are read to their end this way. The count is the number of names behind the message: none in 2,472 calls, and one, two or four in 147. Each value is a variable: of the script, of another script, or a global. A number in the text is no value. One call has a number there, a 1, and it is the number at the end; that number is 0 in all others. What it does is not shown.

The warning has the same parts without the number at the end, with a text in the place of the form: 113 calls, one of them with a value.
