---
id: knvse-override-folder-names
spec: knvse/animation-folders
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

# Observation: how the folders under AnimGroupOverride are named in installed mods

## Question

What are the two view folders inside an override folder called, and how are form folders spelled (leading zeros, letter case)?

## Hypothesis

The view folders carry a leading underscore, as the game's own animation tree does, and form folders are hexadecimal without leading zeros.

## Tried above

- rung 1: the mod's documentation tab writes the view folders with the underscore in its prose and without it in its examples as saved; it shows form folders without leading zeros and says nothing on case.

## Inputs

The player's own installed animation mods that ship an AnimGroupOverride folder. Walk the folder trees and count folder names by shape. No file content is read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| view_folders_with_underscore | count | folders | View folders whose name starts with an underscore |
| view_folders_without_underscore | count | folders | View folders whose name does not |
| form_folders_with_leading_zero | count | folders | Form folders whose name starts with 0 |
| form_folders_lower_case | count | folders | Form folders with lower-case hexadecimal letters |
| context_folder_kind | enum | none | Which of Mod1, Mod2, Mod3, Male, Female, Hurt, Human occur |
| mods_sampled | count | mods | How many mods were walked |

## Expected

All view folders carry the underscore; few or no form folders have leading zeros.

## Proved wrong by

View folders without the underscore in mods that are known to work, in which case both spellings must be accepted.

## Result

Not run yet.
