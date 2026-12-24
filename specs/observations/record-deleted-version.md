---
id: record-deleted-version
spec: records/record-winner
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

# Observation: what the game does with a deleted version of a record

## Question

Does a version with the deleted flag hide the object when it is the last one, and does a later version without the flag bring it back?

## Hypothesis

Yes to both. The deleted version is a version like any other: the last one decides.

## Tried above

- rung 1: the xEdit manual says that a deleted version hides the original, and a list for sorting plugins gives as a reason that deleted objects stay deleted only when nothing later holds them (specs/records/record-winner.md C6 and C7). Neither tells what the game does in detail, and the second is a side remark.
- rung 2: the data files show which records are deleted, not what becomes of them.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. Three plugins made by this project, all without the master flag, each with the base master; D and L have M as a master too.

The numbers are object indexes of M. In D and L, whose second master is M, the records have the top byte 01.

- M defines a miscellaneous item 000800 and a static 000801, and places a reference 000802 of the item and a reference 000803 of the static in a cell of its own. Both are persistent. A script of M holds the item and both references in variables.
- D holds 000800 and 000802 with the deleted flag and nothing else in the record, and 000803 with the flag and all its fields.
- L holds 000800, 000802 and 000803 without the flag, with all their fields; the item has the weight 5 instead of 1.

The load order is set by the dates of the files and checked with GetModIndex before each run. Find a form with three functions of the extender itself: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. In every run, move the player into the cell of M with the console before anything is read. The calibration comes first: with M alone all four objects are found, the item weighs 1, and GetRefs lists both references in the cell.

Then run M with D; M, D, L; and M, L, D, each from a fresh start and three times. Record for each object whether it is found, whether the references are listed in the cell, and whether GetDisabled is 1 for them. In a run of its own, let the script of M add the item to the player.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| order | enum | none | Which plugins are active, in which order |
| object | id | none | 000800, 000802 or 000803 |
| found | bool | none | Whether IsFormValid finds the form |
| in_cell | bool | none | For references, whether GetRefs lists it |
| is_disabled | bool | none | For references that are found, what GetDisabled returns |
| weight | float | none | Weight of the item, when it is found |
| game_ended | bool | none | Whether the game stopped |

## Expected

| Order | Objects found | References in the cell | Weight |
| --- | --- | --- | --- |
| M, D | none of the three | none | not read |
| M, D, L | all | both | 5 |
| M, L, D | none of the three | none | not read |

Whether the script of M can use the deleted item is not predicted; the game may stop.

## Proved wrong by

Judge the item and the references on their own:

- With M, D an object is found and in play: the flag does not hide it.
- With M, D, L an object is missing: one deleted version is enough, wherever it stands.
- With M, D, L the weight is 1: the game goes back to the first version and not to the last.
- An object that is found, and disabled or not in its cell, is a state of its own; write it down.

## Result

Not run yet.
