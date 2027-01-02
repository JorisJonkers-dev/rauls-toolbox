---
id: plugin-form-id-top-byte
spec: esm/form-ids
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-14
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: lane-report-game-data-observed
runs: 2
reproduced-by: none
---

# Observation: the top byte of a form id as an index into the master list

## Question

Is the top byte of a form id in a plugin an index into the plugin's own list of masters, with the number of masters naming the plugin itself, and does a plugin follow this for every record?

## Hypothesis

The top byte below the master count names a master, the top byte equal to the master count names the file itself, and no id has a top byte above the count.

## Tried above

- rung 1: the editor wiki (specs/esm/form-ids.md C3) says the master byte counts positions in the master list; nothing there says what happens above the count.

## Inputs

For every record of every plugin, count the top byte against the number of MAST entries of the header record. For ids below the count, look up whether the named master defines a record with that object index. The lane test is `game_data_observed_form_id_top_byte_indexes_the_master_list_and_the_plugin_follows_its_masters`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_form_id_top)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| record_ids_by_top_byte | count | records | Record ids with the top byte below, equal to, and above the master count |
| below_count_naming_a_master_record | count | records | Ids below the count that the named master defines |
| references_resolving_by_index | count | ids | Reference ids that resolve to a record by the index reading |
| master_counts | count | plugins | How many masters each plugin has |

## Expected

Below the count: ids that a master defines. Equal: the plugin's own records. Above: none.

## Proved wrong by

Many ids above the count, or many ids below the count that the named master does not define.

## Result

Supported with exceptions that stay unexplained. New Vegas record ids, 629,788 in all: 1,363 below the master count, 628,424 equal to it and 1 above it (a placed reference with top byte 02 in a plugin of one master). Fallout 3: 1,862 below, 930,300 equal, 6 above (3 INFO, 2 QUST, 1 REFR). Of the ids below the count, 1,324 of 1,363 (New Vegas) and 1,862 of 1,862 (Fallout 3) name a record that the master defines; the other 39 in New Vegas lie in 5 of 9 plugins, are not deleted records and are not defined by any plugin of the roots, and the data does not say why. References resolve by the index reading for 82,817 of 83,387 ids with a top byte below the count and 433,702 of 434,624 with a top byte equal to it, and every unresolved one has an object index below 0x1000. No claim about the top byte 00 meaning the first master or any master can be decided here: every plugin has 0 or 1 master (New Vegas 1 with none and 9 with one, Fallout 3 1 with none and 5 with one). What the game does with an id above the count is not decided by data.

On 2027-01-01 the same test, with a mods folder that holds other copies of the base masters, counted 1 such id in place of 39: the test matches masters by name across the game root and the mods root. Without `NVENGINE_GAME_DATA_MODS` it counts 39 as above.
