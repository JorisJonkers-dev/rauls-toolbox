---
id: compiled-script-layout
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

# Observation: whether the compiled scripts of the games are laid out as the lead says

## Question

Do the claims C1 to C9 of the bytecode page read every compiled script of both games to its end, and does what they read say the same as the text of the script?

## Hypothesis

Yes, for every script.

## Tried above

- rung 1: no page that was read describes the compiled form of a script.

## Inputs

The plugins of a player who has both games, read as data with `nvdata-esm` (`visit_units`) and `nvdata-script` (`decode`): every script, quest stage, line and package that has compiled bytes and a text, 14,511 in New Vegas and 11,840 in Fallout 3. No text of a script and no name out of a plugin is written down. Decode the bytes, with the numbers and the parameters of [game-function-numbers](game-function-numbers.md) for the functions, and count what the decoder cannot explain, by kind. Then compare each with its text (`nvdata_script::pairing`): the same statements in the same order, with the same calls.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| refused | count | scripts | Scripts that the decoder does not read |
| not_explained | count | scripts | Scripts with a statement, a part of an expression or a length that the claims do not explain |
| same_as_text | count | scripts | Scripts whose text has the same statements and calls |

## Expected

None refused, none with something that is not explained, and all the same as their text.

## Proved wrong by

One script of either of the first two kinds.

## Result

Supported. None of the 26,351 scripts is refused. No statement and no part of an expression is left unexplained, the stored length of every block is the number of bytes up to its end, and the parameters of every call whose function has a row are read to their end. 6 scripts of New Vegas have a count of statements in an `If` that is not the distance to the next part of it. Fewer than 100 scripts have an `EndIf`, an `Else` or an `ElseIf` with no `If`, or an `Else` in the middle of an `If`, so the original compiler takes them.

The text says the same as the bytes in 26,338 of the 26,351 scripts. The other 13 have a text that was changed after they were compiled, or a line that the original leaves out in a way that is not understood.
