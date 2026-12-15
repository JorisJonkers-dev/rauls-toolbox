---
id: tweaks-fresh-settings-file
spec: tweaks/identity-and-settings-model
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-14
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

# Observation: the settings file the plugin writes when none exists

## Question

When the original plugin starts with no settings file, which sections and keys does it write, with which values, and in which order?

## Hypothesis

The written file holds every key of the six register files of this folder with the default stated there, every main switch that is a choice is 0, and keys of one section stay together.

## Tried above

- rung 1: read the readme, the description and the changelog; they describe the filling-out and give defaults for some keys only. One player's shared file gives values, but those are that player's choices, not defaults.

## Inputs

The original game with the script extender and the plugin in the version under test, no other mods, and no settings file of the plugin. Start the game to the main menu and close it. The file the plugin wrote is then read as data: section names, key names, values. Comments are counted, not recorded.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| section_count | count | sections | Sections in the written file |
| key_count | count | keys | Keys in the written file |
| key_position | order | none | Place of each key within its section |
| switch_value | bool | none | Value of each key with the prefix b |
| integer_value | int | none | Value of each key with the prefix i |
| fraction_value | float | none | Value of each key with the prefix f |
| comment_lines | count | lines | Lines that are comments |

## Expected

A file with the sections Tweaks, Hotkeys, INI and one section per feature that has options; all switches of section Tweaks at 0 except the few the readme marks as on.

## Proved wrong by

A key of the register that the fresh file lacks, a key in the fresh file that neither the readme nor the register names, or a main switch that is 1 without the readme marking it.

## Result

Not run yet.
