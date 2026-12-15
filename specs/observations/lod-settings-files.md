---
id: lod-settings-files
spec: lod/lod-settings-file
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

# Observation: the settings files of distant terrain in the data of the two games

## Question

Does the data of New Vegas or Fallout 3 hold a settings file for distant terrain of the 16-byte layout and the extension lod that Skyrim uses?

## Hypothesis

No file has the extension lod or the 16-byte layout; the settings for distant terrain are in files of another extension and another layout.

## Tried above

- rung 1: the page for Skyrim (specs/lod/lod-settings-file.md C1 and C2) is documented; C3 says New Vegas differs and is a hypothesis.

## Inputs

Walk every archive entry and every loose file of the roots, count by extension, by folder name and by length, and put the 4-byte words of each settings file in classes (zero, whole number, float with a fraction, the shared value 4); no value other than 4 is recorded. The lane test is `game_data_observed_distant_terrain_settings_are_not_files_of_the_skyrim_layout`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_distant_terrain)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| files_with_extension_lod | count | files | Entries with the extension lod |
| settings_files | count | files | Settings files of the other extension, by length |
| word_classes | count | words | The words of those files per class |

## Expected

No file with the extension lod; the settings files are not 16 bytes.

## Proved wrong by

A file with the extension lod or a settings file of 16 bytes.

## Result

Supported for the extension and the size, not for the fields. No entry of any archive and no loose file has the extension lod. The settings are files with the extension dlodsettings in a folder named lodsettings: 25 in the New Vegas root and 28 in the Fallout 3 root, each exactly 24 bytes. The first 4-byte word is 4 in every file; the other words are small whole numbers and numbers with a fraction. The 16-byte layout of Skyrim therefore does not apply. The meaning of the 24-byte layout is not decoded here and stays open.
