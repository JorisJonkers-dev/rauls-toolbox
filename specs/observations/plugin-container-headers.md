---
id: plugin-container-headers
spec: esm/container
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

# Observation: the header sizes, the group types and the subrecord framing of the plugins

## Question

How many bytes are the record header and the group header of the plugins of New Vegas and Fallout 3, in which order are their fields, which group types occur and how is a group label read, and do the subrecords of every record tile its data?

## Hypothesis

A record header and a group header are both 24 bytes, a group size counts its own header, the group types are 0 to 10, and the subrecords of every record fill its data exactly with the size marker XXXX always followed by a subrecord of size 0.

## Tried above

- rung 1: the Oblivion page gives 20 bytes for both headers (specs/esm/container-oblivion-page.md). No public page for the later games was read for this; the claim about 24 bytes stayed a hypothesis from the lead.

## Inputs

Read every plugin of the two data roots as bytes, with no decoding of records. Tile each whole file under four pairs of header sizes (record 20 or 24, group 20 or 24) and count the files that tile exactly. Count the group types and the readings of the group labels, the values of the header fields that are format facts, the subrecords of each record, and the order of the subrecords of the header record. The lane tests are `game_data_observed_plugin_record_and_group_headers_are_24_bytes_in_the_order_the_layouts_state`, `game_data_observed_group_types_and_the_reading_of_their_labels` and `game_data_observed_subrecords_tile_every_record_and_the_extended_size_marker_precedes_a_zero_size`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_plugin_record | test(game_data_observed_group_types | test(game_data_observed_subrecords)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| files_tiling_under_header_pair | count | files | Plugins whose whole length tiles under each pair of header sizes |
| group_type_occurrences | count | groups | Groups per type number |
| label_reading_holds | count | groups | Groups whose label reads as the layout says, per type |
| records_whose_subrecords_tile | count | records | Records whose subrecords end exactly at the data end |
| extended_size_markers | count | subrecords | XXXX subrecords and how many are followed by a size of 0 |
| header_record_form_version | enum | none | The form-version values of the header record |

## Expected

The pair 24 and 24 tiles every plugin and no other pair tiles any; group types 0 to 10; every record tiles.

## Proved wrong by

A plugin that tiles under a pair other than 24 and 24, a group of size below 24, a record whose subrecords overrun its data, or an XXXX followed by a non-zero size.

## Result

Supported. Of 10 plugins in the New Vegas root and 6 in the Fallout 3 root, all tile under 24 and 24 and none tiles under 20 and 20, 20 and 24, or 24 and 20 (the staging copy: 10 of 10 tile under 24 and 24). No group has a size below 24, so the size counts the header. The header record has form id 0 and flag 0x1 set in all plugins, all of which are master files. The HEDR count equals the records and groups after the header record when groups are counted at every depth (10 of 10 and 6 of 6) and never equals the count of top-level items. The header version float is 1.32 in 5 New Vegas plugins, 1.33 in 1, 1.34 in 4, and 0.94 in all 6 of Fallout 3. The header record has the subrecords HEDR, CNAM, then MAST and DATA pairs, then ONAM, in this order; every MAST is followed by an 8-byte DATA of zeros (9 pairs in New Vegas, 5 in Fallout 3). The ONAM list is a multiple of 4 bytes in every plugin that has one, and every id in it is a record of the same plugin (743 of 743 in New Vegas, 896 of 896 in Fallout 3); of the 1,325 records of New Vegas plugins with a list that carry a master byte below the master count, 743 are listed, and the same for 896 of 1,862 in Fallout 3; the ONAM list holds only the types ACHR, ACRE, LAND, NAVM and REFR, and why the other overridden records are not listed is not decided here. The record form version is 15 for 625,507 of about 629,800 New Vegas records and for 684,057 of 932,174 Fallout 3 records, and lies between 1 and 15 in all. The version-control field at offset 16 is non-zero in 629,782 of 629,798 New Vegas records.

Group types 0 to 9 occur; type 10 does not occur in either root, and no type above 10 occurs. New Vegas group counts by type 0 to 9 are 591, 39, 65, 254, 162, 840, 43,612, 18,869, 512 and 43,584. The label of type 0 is four type characters in every group. The label of types 1, 6 and 7 is the form id of the record before the group, read little-endian in every group (the high-byte-first reading matches in 1 group of type 6 and 1 of type 7, both palindromes). Types 8 and 9 repeat the label of the enclosing cell-children group in every group. For interior blocks and sub-blocks the block number is the last decimal digit of the object index of the cell and the sub-block number the digit before it (516 of 516 in New Vegas, 637 of 637 in Fallout 3). For exterior groups the label holds y first, then x, as two signed 16-bit numbers; type 4 covers 32 by 32 cells (44,042 groups in New Vegas, 50,408 in Fallout 3, all) and type 5 covers 8 by 8 (all); the x-first reading fits only 5,365 and 3,689 groups by chance. Of the four 16-bit fields after the type, the first two are non-zero in every group, the low byte of the first is a day number from 1 to 31 in every group, and the last two are sometimes 0.

Every record's subrecords tile its data exactly: 629,798 of 629,798 records in New Vegas and 932,174 of 932,174 in Fallout 3. The XXXX marker occurs 5 times in New Vegas and 6 in Fallout 3, always in a WRLD record, and every one is followed by a subrecord of size 0. Not decided here: the meaning of the second and third group fields, which are sometimes 0.
