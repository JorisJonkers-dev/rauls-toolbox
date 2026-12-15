---
id: archive-name-hash-prose
spec: bsa/archive-layout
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

# Observation: the stored name hashes of the archives against the crate's hash and the order of the records

## Question

Does the preparation of a name described on the archive page (lower case, backslash, no separator at the ends of a folder path, the file name alone with its extension) give, with the crate's own hash function, the hash that every archive stores, and are the records stored in rising order?

## Hypothesis

The stored hash of every folder and file equals the function of the crate for the name as the page prepares it, and the records are in rising order of hash.

## Tried above

- rung 1: the archive page (C17 and C19) states the preparation and the order. The arithmetic of the hash is not derived or read for this observation; only the crate's function is called.

## Inputs

Take each name found in the archive, prepare it as the page says, call `name_hash` of the crate, compare with the stored hash, and compare neighbours. The lane test is `game_data_observed_archive_name_hashes_equal_the_stored_hashes_and_records_are_sorted`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_archive_name_hashes)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| stored_equals_computed | count | names | Folders and files whose stored hash equals the computed one |
| stored_differs | count | names | The same with a difference |
| neighbours_out_of_order | count | pairs | Neighbours not in rising order of the unsigned 64-bit hash |
| neighbours_equal | count | pairs | Neighbours with equal hashes |

## Expected

All equal; none out of order; none equal.

## Proved wrong by

A stored hash that differs from the computed one, or an out-of-order pair.

## Result

Supported. New Vegas: 4,584 of 4,584 folders and 182,177 of 182,177 files store the computed hash; Fallout 3: 2,923 and 159,155. No stored hash differs. No pair of neighbouring folders is out of order or equal, and none of the files within a folder is (checked as unsigned 64-bit numbers). So the preparation of the page is consistent with the function of the crate, and the order of the page holds for every archive. This does not show that the arithmetic of the function is right except where it agrees with the stored values, which it does for all 348,839 names.
