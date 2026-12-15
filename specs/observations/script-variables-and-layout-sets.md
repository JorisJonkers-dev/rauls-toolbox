---
id: script-variables-and-layout-sets
spec: records/layouts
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

# Observation: the type values of script variables, the global type letters and the two layout sets

## Question

Which type values do script variables and globals hold in the data, do the layouts of the two games differ in the record types the layouts page names, and does every fully decoded record encode back to its bytes?

## Hypothesis

A script variable has one of two type values (int or float) and no separate value for short or long; a global has one of three letters; the Fallout 3 layouts differ from those of New Vegas only for CONT, DOBJ, PACK and REGN; every decoded record encodes back unchanged.

## Tried above

- rung 1: the language page (specs/script/language-variables-and-values.md C1) says short and long are the same as int; the layouts page (specs/records/layouts.md C10 and C12) is from the lead.

## Inputs

Count the type byte of every variable entry of a script record and the type letter of every global; decode every plugin with both layout sets and count the records fully decoded by each; run the lane's existing test that decodes every record and encodes it back. The lane tests are `game_data_observed_script_variables_hold_two_type_values_and_globals_three_letters`, `game_data_observed_fallout_3_layouts_differ_from_new_vegas_layouts_in_the_record_types_the_spec_names` and `game_data_every_record_of_a_covered_type_decodes_and_encodes_back`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_script | test(game_data_observed_fallout_3_layouts | test(game_data_every_record)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| variable_type_values | count | variables | Script variables per type byte |
| global_type_letters | count | globals | Globals per letter |
| record_types_decoding_differently | count | types | Record types that decode in full under one layout set and not the other |
| encode_back_same | count | records | Records that encode back to the same bytes |

## Expected

Two variable type values; three letters; the four record types; no record encodes back differently.

## Proved wrong by

A third variable type value, a fourth letter, a differing record type outside the four, or a record that encodes back differently.

## Result

Supported for the parts counted. Variable type values: only 0 and 1 occur (New Vegas 3,005 and 8,116; Fallout 3 1,960 and 6,141); there is no separate value for short or long. Global letters: f, l and s (New Vegas 31, 5 and 219; Fallout 3 21, 2 and 202). Layout sets: decoding the Fallout 3 plugins with the New Vegas layouts decodes fewer records in full only for DOBJ, PACK and REGN, and decoding the New Vegas plugins with the Fallout 3 layouts is worse only for DOBJ; CONT shows no difference in the number of fully decoded records, so the record type CONT of the claim is neither shown nor refuted. The decode and encode test (6,540,728 subrecords in the two game roots; 6,524,673 decoded, 16,055 not known to the layouts, none with trailing bytes and none refused) has 1,561,570 records that encode back to the same bytes and none that differs; 386 records decode only in part and 16 are of types without any layout. Not decided by data: Windows-1252 for text (C5 of the layouts page), the names of the flag bits (C9), and which of two disagreeing layouts is right (C11).
