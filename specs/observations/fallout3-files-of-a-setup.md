---
id: fallout3-files-of-a-setup
spec: none
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: the files around an installed Fallout 3 that a mod manager reads

This request serves no behaviour spec but the table of the two games, `crates/nvmod-core/src/games.rs`, and the page [profiles](../../docs/features/profiles.md).

## Question

Which names do Mod Organizer 2, the script extender FOSE and Steam give to the files of a setup of Fallout 3, and does Fallout 3 load a master of a DLC that the list of plugins does not name?

## Hypothesis

- H1: `ModOrganizer.ini` of an instance for Fallout 3 has `gameName=Fallout 3`.
- H2: FOSE writes a file beside a save with the same name and the ending `.fose`.
- H3: A plugin of FOSE exports `FOSEPlugin_Query` and `FOSEPlugin_Load`.
- H4: The file `appmanifest_22370.acf` or `appmanifest_22300.acf` names the folder of the game in `installdir`, which begins with `Fallout 3`.
- H5: Fallout 3 loads the masters that `plugins.txt` names and no other one. New Vegas also loads those that have a `.nam` file.

## Tried above

- rung 1: the pages that the table names give the loader, the folder and the versions of FOSE, the numbers in the stores and the folder of the player's files. None gives the five facts of this request. The page of the readme of FOSE says which functions a plugin has, not how a library exports them.
- rung 2: no copy of Fallout 3 is on the machine that wrote this.

## Inputs

A copy of Fallout 3 of the version 1.7.0.3 with all its DLC, FOSE, one small plugin of FOSE that the player has, and an instance of Mod Organizer 2 for it. H1 to H4 read files as data and start nothing but the game itself for H2. H5 is read from the running game.

1. Read the line `gameName` in `ModOrganizer.ini`. Record whether it is the text of H1.
2. Start the game with FOSE, make one save, leave. List the endings of the files in the folder of the saves that have the name of the save.
3. Read the names of the exports of the plugin library with `raul inspect dll`. Record whether each name of H3 is there, and how many other names begin with `FOSEPlugin`.
4. Read `installdir` in the manifest of the game on Steam. Record the number in the name of the file and whether the folder begins as H4 says.
5. Take one DLC master out of `plugins.txt`, leave the file in `Data`, start the game and load no save. In the console, read the number of loaded plugins and whether the DLC is loaded, with the functions that FOSE has for it. Then put the line back and do the same.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| organizer_name_as_expected | bool | none | Whether `gameName` is the text of H1 |
| files_of_one_save | count | files | How many files one save makes |
| co_save_ending_as_expected | bool | none | Whether the second one ends in `.fose` |
| exports_as_expected | count | names | How many of the two names of H3 the library exports |
| other_exports | count | names | How many other exports begin with `FOSEPlugin` |
| steam_number | id | none | The number in the name of the manifest |
| folder_as_expected | bool | none | Whether `installdir` begins with `Fallout 3` |
| dlc_listed | bool | none | Whether `plugins.txt` names the DLC in this run |
| dlc_loaded | bool | none | Whether the game says that the DLC is loaded |
| loaded_plugins | count | plugins | How many plugins the game loaded |

## Expected

True, 2, true, 2, 0, 22370 or 22300, true. Without the line `dlc_loaded` is false and `loaded_plugins` is one lower than with it.

## Proved wrong by

Another name in `gameName`: Raul then does not see that the instance is one of Fallout 3 and refuses the import. Another ending: Raul then leaves the file of FOSE behind when it copies or deletes a save. An export that is missing or an unknown one: Raul then says that a plugin of FOSE is none. A folder that begins with another name says nothing about Raul, which takes the folder from the manifest. `dlc_loaded` true without the line: Raul then has to treat the DLC of Fallout 3 as it treats those of New Vegas.

## Result

Not run yet.
