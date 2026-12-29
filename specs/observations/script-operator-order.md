---
id: script-operator-order
spec: script/language-expressions-and-calls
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

# Observation: in which order a compiled script works out operators

## Question

In which order does the plain language work out `&&` and `||`, and two operators of one rank, where the text has no brackets?

## Hypothesis

`&&` comes before `||`, as in the language of the script extender, and operators of one rank go from left to right.

## Tried above

- rung 1: no page that was read ranks the operators of the plain language. Examples on four pages settle products, sums and comparisons (language-expressions-and-calls). The page on the extended language ranks its own (xnvse-expressions C3).

## Inputs

The plugins of a player who has both games, read as data with `nvdata-esm` (`visit_units`) and `nvdata-script` (`decode`): every script, quest stage, line and package that has compiled bytes and a text, 14,511 in New Vegas and 11,840 in Fallout 3. No text of a script and no name out of a plugin is written down. Compile each text with `nvdata-script-compile` and compare the postfix form of each expression with the one in the bytes. Take the scripts for which the compiler notes that the order changes the value.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| or_first | count | scripts | Scripts with `&&` and `\|\|` and no brackets, whose bytes work out `\|\|` first |
| and_first | count | scripts | The same with `&&` first |
| left_first | count | scripts | Scripts with two operators of one rank whose order matters, worked out from left to right |
| right_first | count | scripts | The same from right to left |

## Expected

Every script has `&&` first and goes from left to right.

## Proved wrong by

One script whose bytes have `||` first, or go from right to left.

## Result

Half of it is wrong. `||` is worked out **before** `&&` in all 18 scripts where it matters (14 in New Vegas and 4 in Fallout 3): `a || b && c` is `(a || b) && c`, and `a && b || c` is `a && (b || c)`. This is the opposite of the language of the script extender. From left to right is right in all 10 scripts where it matters (3 and 7). Which of two comparisons in a row comes first is not shown: no script has it.
