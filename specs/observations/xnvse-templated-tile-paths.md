---
id: xnvse-templated-tile-paths
spec: script/xnvse-ui
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-14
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

# Observation: which tile the old and the new trait functions reach for children made from a template

## Question

For a menu whose list entries are made from a template, which tile does a trait path with a numbered segment reach through GetUIFloat, and which through GetUIFloatAlt?

## Hypothesis

The two functions reach the same tile for children written in the menu's XML, and different tiles, or a tile and nothing, for children made from a template at run time.

## Tried above

- rung 1: read the pages of the seven trait functions. They say the old functions are faulty for templated children and that the Mod Configuration Menu depends on the fault, and link a page on the fault that is not in the archive (wanted list).

## Inputs

The original game with the script extender, and a synthetic menu of this project's own: one list whose three entries are written in the XML and one list whose three entries are made from a template by script. Each entry carries a user trait with a distinct number (11, 12, 13 and 21, 22, 23). A script reads that trait through both functions with the numbered path form for the numbers 0 to 3, and with the asterisk form.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| list_kind | enum | none | Written entries or templated entries |
| segment_number | int | none | The number after the colon in the path |
| old_function_value | float | none | What GetUIFloat returns |
| new_function_value | float | none | What GetUIFloatAlt returns |
| asterisk_value_old | float | none | What GetUIFloat returns with the asterisk form |
| asterisk_value_new | float | none | What GetUIFloatAlt returns with the asterisk form |

## Expected

Equal values from both functions for the written list. For the templated list, a difference in at least one row, which names the fault; the rows also settle whether the count starts at 0 or 1.

## Proved wrong by

Equal values from both functions in every row of the templated list.

## Result

Not run yet.
