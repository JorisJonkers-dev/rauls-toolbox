---
id: script-reference-list-order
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

# Observation: in which order a compiled script lists its forms

## Question

A compiled script has a list of the forms and the `ref` variables that it names, and its bytes name them by their place there. In which order are they?

## Hypothesis

In the order in which the text names them first.

## Tried above

- rung 1: no page that was read says it (bytecode C11 has the numbers and not their order).

## Inputs

The plugins of a player who has both games, read as data with `nvdata-esm` (`visit_units`) and `nvdata-script` (`decode`): every script, quest stage, line and package that has compiled bytes and a text, 14,511 in New Vegas and 11,840 in Fallout 3. No text of a script and no name out of a plugin is written down. Compile each text with `nvdata-script-compile` and take the scripts whose program is the one of the bytes when each number is replaced by what it stands for. For each two entries that follow each other in the order of the text, note where each is named first (before the point of a statement, in a condition, as a parameter) and whether the list has them in the same order.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| in_text_order | count | scripts | Scripts whose list has the order of the text |
| callers_first | count | scripts | Scripts whose list has first what a statement calls something on, in the order of the text, and then the rest in the order of the text |
| neither | count | scripts | Scripts whose list has another order |

## Expected

Every list has the order of the text.

## Proved wrong by

A list with another order.

## Result

The hypothesis is wrong for one script of seven, and the second rule holds: the list begins with the forms and `ref` variables on which a **statement** calls something (`Lever.Activate`, not `if Lever.GetDisabled`), and the others follow in the order of the text. Of 18,969 lists of the same length as ours, 18,923 have this order (10,371 of 10,401 in New Vegas and 8,552 of 8,568 in Fallout 3). In the 2,626 scripts in which the two rules differ, 2,584 follow the second. The other 46 are not explained; a script that was changed often may keep places of before.
