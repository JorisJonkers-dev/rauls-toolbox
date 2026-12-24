---
id: record-winner-last-plugin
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

# Observation: whether the last plugin wins a record, and wins it as a whole

## Question

When three plugins hold the same record, does the game use the version of the last one alone, for every field?

## Hypothesis

Yes. Every value comes from the version of the last plugin, also a value that this version only repeats from the first, and a part that it leaves out is not taken from an earlier version.

## Tried above

- rung 1: three manuals say that the last plugin wins and show by example that the change of an earlier one is lost (specs/records/record-winner.md C1 and C2). None states it field by field, and one speaks of exceptions without naming the kinds (C3).
- rung 2: the data files show the versions, not which one the game uses.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. Three plugins made by this project, all without the master flag, each with the base master; P2 and P3 have P1 as a master too. The numbers are object indexes of P1; in P2 and P3, whose second master is P1, these records have the top byte 01. The placed reference is persistent.

| Record | P1 | P2 | P3 |
| --- | --- | --- | --- |
| miscellaneous item 000800 | weight 1, value 10, script S1 | weight 2, value 10, script S2 | weight 1, value 30, no script |
| placed reference 000801 of the item, in a cell of P1 | scale 1 | scale 2 | not in the plugin |
| leveled list 000802 | item A | item B | item C |

The load order is set by the dates of the files and checked with GetModIndex before each run. Find a form with three functions of the extender itself: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. Read the weight with GetWeight, the value with GetItemValue, the script with GetScript and the scale with GetScale. For the list, add it 50 times to an empty container and count A, B and C with GetItemCount; its three entries have level 1 and no chance of nothing.

In every run, move the player into the cell of P1 with the console before the scale is read. The calibration comes first: with P1 alone every value is that of the first column.

Then run P1 with P2; P1, P2, P3; and P1, P3, P2, each from a fresh start and three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| order | enum | none | Which plugins are active, in which order |
| weight | float | none | Weight of the item |
| value | int | none | Value of the item |
| script | enum | none | S1, S2 or none |
| scale | float | none | Scale of the placed reference |
| from_list | count | items | How many of A, of B and of C the list gave in 50 draws |

## Expected

| Order | weight | value | script | scale | list |
| --- | --- | --- | --- | --- | --- |
| P1, P2 | 2 | 10 | S2 | 2 | B only |
| P1, P2, P3 | 1 | 30 | none | 2 | C only |
| P1, P3, P2 | 2 | 10 | S2 | 2 | B only |

## Proved wrong by

Judge each kind of record on its own. With P1, P2, P3:

- Weight 2 with value 30: the game joins the changed fields of several versions.
- Script S2 or S1: it keeps a part that the last version leaves out.
- A list that gives more than C: lists are joined.
- Weight 2, value 10 and S2: the last plugin does not win at all; see whether the order of P2 and P3 matters.

## Result

Not run yet.
