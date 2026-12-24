---
id: record-master-flag-override-list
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

# Observation: whether a plugin with the master flag wins a placed object that its ONAM list leaves out

## Question

When a plugin with the master flag changes a placed object of its master, does the game use the change only if the ONAM list in the header names the object?

## Hypothesis

Yes for objects that are not persistent: without the entry in ONAM the change is not used. Persistent objects and plugins without the master flag do not need the list.

## Tried above

- rung 1: the page on the header record says that ONAM lists overridden records and names their kinds (specs/records/record-winner.md C9). It does not say what the game does with the list. That it can matter at all is a guess from the kinds it names, which are those that belong to a cell.
- rung 2: the data files can show which plugins carry the list and whether it is complete. They cannot show what happens without it.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. Two plugins made by this project:

- M, with the master flag and the base master, has a cell with two references of one static: 000801, which is persistent, and 000802, which is not. Both have the scale 1.
- C, with the base master and M as masters, gives both references the scale 2. Its records and its ONAM list name them with the top byte 01, the place of M in its list.

C is made in four forms: with and without the master flag, and with and without an ONAM list that names both references. The rest of the four files is the same.

The load order is set by the dates of the files and checked with GetModIndex before each run. The calibration comes first: with M alone both references have the scale 1. Then run M with each form of C, from a fresh start and three times. Enter the cell and read the scale of both references with GetScale; reach 000802 through GetRefs, since it is not persistent.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| master_flag | bool | none | Whether C has the master flag |
| has_onam | bool | none | Whether C has the ONAM list |
| reference | id | none | 000801 or 000802 |
| scale | float | none | What GetScale returns |

## Expected

| C | 000801, persistent | 000802, not persistent |
| --- | --- | --- |
| without the master flag, with or without ONAM | 2 | 2 |
| master flag, with ONAM | 2 | 2 |
| master flag, without ONAM | 2 | 1 |

## Proved wrong by

With the master flag and without ONAM, 000802 has the scale 2: then the list changes nothing here and the last version always counts. If 000801 has the scale 1 as well, the list is needed for every placed object. If C without the master flag gives 1 without ONAM and 2 with it, the list is needed for every plugin and not only for those with the flag. If C gives 1 without the flag and with ONAM, the test plugins are wrong and the run says nothing.

## Result

Not run yet.
