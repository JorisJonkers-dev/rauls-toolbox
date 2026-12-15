---
id: tweaks-command-opcode-and-version-checks
spec: tweaks/identity-and-settings-model
rung: 2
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

# Observation: the opcode of StewieGetValue and the versions and settings that dependent mods ask for

## Question

Which opcode in 0x2132 to 0x213F does StewieGetValue compile to, which version numbers do dependent mods compare the plugin's reported version with, and which key and section pairs do they ask for?

## Hypothesis

Every call of StewieGetValue in the player's mods compiles to one opcode with one string argument, and every version comparison uses a number of the form major times 100 plus minor.

## Tried above

- rung 1: read the GECK Wiki pages of the command, of the plugin and of the opcode ranges, the mod's description, readme and changelog; the opcode, the reported version number and the thresholds mods use are stated nowhere.

## Inputs

The plugin files of the player's own mods that depend on lStewieAl's Tweaks, read with the project's plugin reader. For every script record: the compiled bytes, walked as a sequence of command calls. Recorded for each call whose opcode lies in 0x2132 to 0x213F, and for each plugin-version query whose string argument is the plugin's registered name. Script text is read only to pair the command name with its opcode; none of it is recorded.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| opcode | int | none | The opcode of a call in the author's range |
| argument_count | count | arguments | How many arguments the call passes |
| setting_pairs | count | pairs | How many distinct key and section pairs the calls ask for |
| version_threshold | float | none | The number a plugin-version query's result is compared with |
| threshold_sites | count | comparisons | How often that threshold occurs across the mods read |

## Expected

One opcode for all calls of the command, one string argument each, and thresholds that read as a version times 100 (960 for version 9.60).

## Proved wrong by

Calls of the command under two opcodes, a call with another argument count, a second opcode of the range in use by a mod, or a threshold that cannot be read as a version times 100.

## Result

Not run yet.
