---
id: menu-mod-files
spec: menus/menu-files
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-28
game: the owner's collection of mods for New Vegas and for both games in one
oracle-class: none
provisional: no
extender: none
language: not read
mods: every mod of a collection that has a menu file or a list of pieces, unchanged
scenario: none
capture: counts-of-menu-mods
runs: 1
reproduced-by: none
---

# Observation: how mods write their menu files, and how they name pieces for the menus of others

## Question

Which forms do the menu files of mods have that the unchanged files have not or seldom, and what stands in the text files in which mods name the pieces that they add to a menu?

## Hypothesis

The menu files of mods are written like those of the games. A line of such a text file names a piece and the menu that it goes into.

## Tried above

- rung 1: the page of the User Interface Organizer that is saved says only that it manages what several mods add to the interface. Its page on Nexus Mods is not saved. The page of the function SetUITypewriter on the GECK wiki has an example with sources without brackets.

## Inputs

The files of the mods as they are on the disk, read as data: every menu file through the reader of this repository, without the files that it puts in, and every text file in the folder `uio/public`. No program and no library of a mod was opened. No line, no name and no text of a mod is written down here.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| menu_files | count | none | Menu files of mods that were read |
| refused_before | count | none | Files of mods that a reader refuses that wants every closing tag to have the name of the open element |
| refused | count | none | Files that the rules of C67 refuse |
| source_without_brackets | count | none | Sources that are one of the words of C20 or C45 without brackets |
| lists | count | none | Text files with names of pieces, and the mods that have one |
| pieces | count | none | Lines that name a piece |
| pieces_with_a_tile | count | none | Those that name a tile as well |
| pieces_into_a_file | count | none | Those that go into a file which menus put in, and not into a menu |
| condition_kind | count | none | Parts of the conditions by their kind |

## Expected

A few files that a strict reader refuses, as in the unchanged games, and lists of one form.

## Proved wrong by

A list with a line that is neither a piece, nor a condition, nor a remark.

## Result

Supported, read on 2026-12-28.

| What | Mods | New Vegas | Fallout 3 |
| --- | --- | --- | --- |
| menu_files | 395 | 121 | 99 |
| refused_before | 13 | 6 | 4 |
| refused | 0 | 0 | 0 |
| source_without_brackets | 5,775 in 15 mods, 4,156 of them in one | 14 in 3 files | 14 in 3 files |

| What | Count |
| --- | --- |
| lists | 26 of 16 mods |
| pieces | 346 |
| pieces_with_a_tile | 284 |
| pieces_into_a_file | 132 |
| condition_kind | the word for yes 266, a file that is there 97, 10 of them turned round, the name of another mod 22, 11 of them turned round |

Five lists have a second line with the word for yes under a condition. The list that the organizer brings itself, for mods without one of their own, has one colon where the others have two, and asks for plugins as well. Files that several mods share the author of the list names from the folder above with two dots.

Three things were read beside the counts. In one much used mod twelve menus read values of the menu for the display, with sibling and the name of that menu at their outermost element (C73). The same mod works the colour of its texts out of two words for colours (C74). And in a mod that lets the player move the parts of the display four groups of the program stand in elements of the mod, and each template has copies beside the element of the game (C45 of menus/display-while-playing).
