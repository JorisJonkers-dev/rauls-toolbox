---
id: plugin-form-id-several-masters
spec: esm/form-ids
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-24
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none loaded; the plugins of the owner's mod folders are read as data
scenario: none
capture: lane-report-game-data-observed
runs: 2
reproduced-by: none
---

# Observation: which master the top byte of a form id names in a plugin with several masters

## Question

In a plugin with two or more masters, does each top byte below the number of masters name the master at that position of the list, and does 00 name the first master only?

## Hypothesis

The top byte is the position in the master list, counted from 0. An id with the top byte 00 names a record of the first master, never one that only a later master defines.

## Tried above

- rung 1: the question 10.4.11 of the xEdit manual (specs/esm/form-ids.md C20) gives this reading for a tool, and the header page of the Oblivion wiki agrees. One sentence of the Oblivion page on form ids can be read as 00 for any master. No page says what is found in plugins of New Vegas.
- rung 2: observation:plugin-form-id-top-byte counted every plugin of the game roots; each has 0 or 1 master, so the two readings give the same answer there.

## Inputs

Plugins of the owner's own mod setup for New Vegas that name two or more masters, with every master present. At least three plugins with two masters and one with three or more. Read them as data with the project's plugin reader; write down no plugin name and no content.

For each record id and each reference id with a top byte below the number of masters:

1. Take the object index (the low three bytes).
2. Look the object index up in every master of the plugin, among the records that this master defines itself.
3. Note whether the master at the position of the top byte defines it, and whether another master does.

Count the ids with the top byte 00 apart from the others. Leave out object indexes below 0x1000, which name default objects of the engine. An id whose object index is defined by exactly one master decides between the two readings; count those apart too.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| plugins_read | count | plugins | Plugins with two or more masters |
| master_count | count | masters | Number of masters, per plugin |
| ids_by_top_byte | count | ids | Ids per top byte below the master count |
| named_by_position | count | ids | Ids whose object index the master at that position defines, per top byte |
| named_only_by_other | count | ids | Ids whose object index only a master at another position defines, per top byte |
| zero_named_only_by_other | count | ids | The same, for the top byte 00 |

## Expected

`named_by_position` is close to the number of ids for every top byte. `named_only_by_other` is 0 or a few single records, and `zero_named_only_by_other` is not larger in share than for the other top bytes.

## Proved wrong by

More than one in a hundred ids of any one top byte that only a master at another position defines, or a plugin in which another order than that of the master list resolves more ids.

## Result

Run on 2027-01-01. **Supported.**

Method: the test `game_data_observed_form_id_top_byte_names_the_master_at_its_place_in_several_masters` in `crates/nvdev-systest/tests/game_data_observed_plugins.rs`. Set `NVENGINE_GAME_DATA` (New Vegas) and `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS` (a folder with one folder per mod), then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(several_masters)'`. Plugins of the same name and the same bytes count once. Masters are matched by file name; a name with several different contents is read as all of them together. The reference ids are the fields that the test collects: land textures, the base of placed references, the parent and the climate of a worldspace and the texture set of a land texture.

`plugins_read`: 104 of 140 distinct plugins of the mod folders have two or more masters, and no master of theirs is missing. `master_count`: 11 have two, 93 have three or more, the most is 20. Of the 44 master names, 11 have several contents.

| Ids below the master count, object index 0x1000 or above | Top byte 00 | Top bytes above 00 |
| --- | ---: | ---: |
| Record ids (`ids_by_top_byte`) | 78,187 | 68,634 |
| of them `named_by_position` | 78,170 | 68,631 |
| of them `named_only_by_other` (`zero_named_only_by_other` for 00) | 1 | 1 |
| of them defined by no master | 16 | 2 |
| Reference ids | 831,048 | 69,183 |
| of them `named_by_position` | 831,048 | 69,175 |
| of them `named_only_by_other` | 0 | 8 |
| of them defined by no master | 0 | 0 |

The worst single top byte is 0A, with 5 of 3,779 ids (0.13 in a hundred) defined only by a master at another place. Of the ids whose object index exactly one master defines, which alone tell the readings apart, 120,967 record ids and 764,076 reference ids name the master at the place of the top byte, and 1 of each names another. In no plugin does another order of the master list name more ids (the best order is found as an assignment problem).

A second reading, in which a master that New Vegas has itself is read from the game folder and not from its copies in mods: record and reference ids together, 909,173 by position, 1 only by another and 61 by none for 00; 137,806, 9 and 2 above 00.

The counts say what the tools that wrote these plugins meant. They do not say what the game does. The two runs gave the same counts.
