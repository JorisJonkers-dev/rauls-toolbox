---
id: tale-of-two-wastelands-interface
spec: menus/wrist-computer
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-28
game: the owner's New Vegas and an installation of Tale of Two Wastelands beside it, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: Tale of Two Wastelands
scenario: none
capture: lane-report-menu-files
runs: 1
reproduced-by: none
---

# Observation: which interface a player has in the two lands of Tale of Two Wastelands

## Question

Does somebody who plays both games in one have another wrist computer, other colours or other menus in the Capital Wasteland than in the Mojave?

## Hypothesis

There is one set of menu files, one pair of colours and one wrist computer, all of them those of New Vegas.

## Tried above

- rung 1: the pages of the mod say that both games are played in the engine of New Vegas, and not what its interface looks like.

## Inputs

The plugins, the archives and the loose files of the installation, read as data beside those of an unchanged New Vegas. No text is written down. Of the plugins: the records of things that are worn on the arm, with their numbers and the paths of their models, and whether a compiled script has one of the words for a colour of the interface. Of the files: those below menus and textures/interface, compared byte by byte.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| menu_files | count | none | Files below menus that win, and how many of them are byte for byte those of New Vegas |
| wrist_computers | id | none | Records of a wrist computer, by the plugin that has them |
| wrist_models | count | none | Different pairs of models of the one that every player gets |
| colour_scripts | count | none | Scripts that name a colour of the interface |
| interface_pictures | count | none | Pictures of the interface that are not those of New Vegas, and for which menu they are |
| world_maps | id | none | The picture of the map of each of the two lands, and from which cell to which cell it goes |
| light_of_the_device | id | none | The lamp whose editor id names the wrist computer, and which plugins change it |

## Expected

One record that every player gets, and no script that sets a colour.

## Proved wrong by

A second wrist computer that a script gives in one of the two lands; a menu file that is not that of New Vegas; a script that names a colour of the interface.

## Result

Supported. Read once on 2026-12-28.

| What | Found |
| --- | --- |
| menu_files | 125, all of them those of New Vegas |
| wrist_computers | 00015038 in the main file of New Vegas and again in the plugin of the mod; none in its copy of the main file of Fallout 3. 0011BACB is the golden one, a thing of its own. 000236D8 and 0011BCF8 are versions for other people |
| wrist_models | 1 for 00015038. The golden one has a model for a woman's arm in the mod that New Vegas does not have |
| colour_scripts | 0 in the three files |
| interface_pictures | 2, both for the glare on a screen; none for the display and none for the wrist computer |
| world_maps | each land has its own, named by the record of its worldspace: cells -35, 35 to 25, -25 for the Mojave, and -30, 30 to 20, -20 for the Capital Wasteland |
| light_of_the_device | 1 record, 0002923E in the main file of New Vegas, which no other plugin changes, and the same in an unchanged Fallout 3: 768 units, colour 194, 245, 209, exponent 1, fade 1.2, no marks |

[wrist-computer](../menus/wrist-computer.md), C42, C44 and C45, take it up.
