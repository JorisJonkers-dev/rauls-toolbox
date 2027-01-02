---
id: plugin-record-missing-from-master
spec: esm/form-ids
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

# Observation: what the game does with a record that has the prefix of a master which does not define it

## Question

Does the original load a record whose top byte names a master when that master has no record with this object index?

## Hypothesis

The record loads as a form of its own under the place of the master, as if the master had defined it, and other plugins with the same master can change it.

## Tried above

- rung 1: the xEdit manual, chapter 18, has a name for such records, injected records, and a function that makes them, so they are known and used by mods. It does not say what the game does with them.
- rung 2: observation:plugin-form-id-top-byte found 39 of them in 5 of 9 plugins of New Vegas that have a master, none deleted, and no plugin of the roots defines them. The data does not say why they are there or whether they load.
- rung 2, on 2027-01-01, the test `game_data_observed_form_ids_that_no_master_explains` (`cargo nextest run -p nvdev-systest --profile game-data -E 'test(no_master_explains)'`, with the variables of the game-data lane). New Vegas, its own files alone: 39 records in 5 plugins; 38 have an object index of 0x1000 or above; 30 are named by a field of exactly 4 bytes in their own plugin, so the plugin itself uses them; no other plugin of the game has a record for any of them. Their types: STAT 10, MESG 5, QUST 5, SCPT 5, ARMO 4, WEAP 4, TXST 3, AVIF 1, MISC 1, SPEL 1. Fallout 3: none. The plugins of the owner's mod folders, with masters read from all copies: 26 such records in 8 plugins, 20 with an object index of 0x1000 or above, 1 named by such a field, none held by another plugin. Files can show that the records are used, not that the game loads them.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. Four plugins made by this project, in this load order after the base master: an empty plugin, so that the place of M in play (02) differs from its place in the lists of T and U (01); M; T; and U. T and U have the masters base master and M. None of the four has the master flag, or the empty plugin would load after M. The empty plugin is active in every run; check with GetModIndex that M is at place 02.

- M defines a miscellaneous item with the object index 000800 and the weight 1.
- T holds an item with the id 01000900 and the weight 2, which M does not define, and a persistent placed reference 02000901 of it in a cell of T. It also changes the item 01000800 of M to the weight 3.
- U holds an item with the id 01000900 and the weight 4.

Find a form with three functions of the extender itself, which are no part of JIP LN: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. Read the weight with GetWeight. The calibration comes first: with M alone the item 000800 of M weighs 1 and nothing is found at the index 000900 of M; with M and T the item 000800 of M weighs 3.

Then run it with M and T, with M, T and U, and with M and U. In each run look for the object index 000900 at the places of M, T and U, as far as they are active, and record the id and the weight. Read the base form of the placed reference in T, the index 000901 at the place of T, with GetBaseObject.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| plugins_active | enum | none | M; M and T; M, T and U; or M and U |
| asked_of | enum | none | M, T or U |
| found | bool | none | Whether the form exists under that plugin |
| id_in_play | id | none | The id of the form |
| weight | float | none | Weight of the item, which tells whose record is in force |
| base_id_in_play | id | none | The base form of the placed reference in T |

## Expected

The form exists at the place of M, as 02000900, and not at the places of T or U. It weighs 2 with M and T, and 4 with M, T and U and with M and U. The placed reference in T has it as its base form.

## Proved wrong by

The form is missing while the calibration holds, exists under T or U instead of M, or keeps the weight 2 when U is active.

## Result

Not run yet.
