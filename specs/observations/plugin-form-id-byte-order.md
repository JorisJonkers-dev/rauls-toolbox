---
id: plugin-form-id-byte-order
spec: records/cell-world-land-oblivion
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

# Observation: the byte order of form ids in the land and reference fields of the plugins

## Question

Are the form ids in the texture fields of LAND records, and in the reference fields of placed references, worlds and land textures, stored low byte first (little-endian) or high byte first, as the land page of the Oblivion editor says for some of its fields?

## Hypothesis

Every form id in these fields is stored little-endian, like every other number of a record.

## Tried above

- rung 1: the land page of the Oblivion editor (specs/records/cell-world-land-oblivion.md) calls the form ids of BTXT, ATXT and VTEX big-endian and the page itself marks this as open.

## Inputs

Read every LAND, REFR, ACHR, ACRE, WRLD and LTEX record, take each form id of the named fields under both byte orders, resolve it against the records the plugin and its masters define (by master byte and object index) and count how many resolve under each reading. The lane test is `game_data_observed_form_ids_in_land_and_reference_fields_are_little_endian`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_form_ids_in_land)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| resolving_under_little_endian | count | ids | Ids that name a record of the expected type when read low byte first, per field |
| resolving_under_big_endian | count | ids | The same when read high byte first |
| unresolved_under_little_endian | count | ids | Ids that do not resolve, with their object index range |

## Expected

Under little-endian nearly every id resolves and under big-endian none do.

## Proved wrong by

A field in which the big-endian reading resolves more ids than the little-endian one.

## Result

Supported, and the big-endian reading of the land page is refuted for these games. New Vegas: the base texture of all 22,067 land records resolves to a land texture record under little-endian and under big-endian 0. The layer textures: 68,025 of 68,025 non-null ids resolve (big-endian 0). The 99 ids of the texture lists in the land texture records resolve 99 of 99 (big-endian 0). Fallout 3: the base texture resolves for 24,664 of 24,742 and the layer textures for 72,226 of 72,320 non-null ids, big-endian 0 in all land fields. The placed-reference base ids resolve 426,267 of 427,760 under little-endian against 99 under big-endian; the parent world and climate of worlds resolve in all cases under little-endian and in none under big-endian. Every id that does not resolve under little-endian has an object index below 0x1000, which names a default object of the engine that no plugin defines; none fails for another reason.
