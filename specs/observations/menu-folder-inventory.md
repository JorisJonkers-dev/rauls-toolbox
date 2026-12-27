---
id: menu-folder-inventory
spec: menus/menu-files
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-25
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: lane-report-menu-files
runs: 2
reproduced-by: none
---

# Observation: what the menu files of both games are made of

## Question

Which elements, traits, operators, entities and included files do the menu files of New Vegas and of Fallout 3 use, how large are they, and which pictures, fonts, sounds and models do they name?

## Hypothesis

Every file is well-formed in the sense of the spec, every element is an object, a trait, an operator or an include that the tutorial names, both games use the same set, and no menu has more than 20,000 elements with its included files.

## Tried above

- rung 1: the tutorial of the GECK wiki names the elements, most traits and the operators, and says itself that it leaves some out. The pages of the Construction Set wiki that it points to refuse automated readers and are asked for in the design page.

## Inputs

The folders of menus of an unchanged New Vegas and an unchanged Fallout 3, read as data from the loose files and the archives through `nvdata-vfs`, and once more from an installation of both games in one. For each game: every file is read as XML by a general reader. Counted are the names of elements and of attributes, which are identifiers of the format like the name of a subrecord. The content of a text is never recorded: only whether a trait holds a number, an entity, a text or operators. For traits that name a file: the extension and whether the file exists. For the file that holds several pictures in one: the number of lines and the number and kind of the fields of a line.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3, both-in-one |
| files | count | none | Menu files, and files that others include |
| file_bytes_max | int | bytes | Size of the largest file |
| elements_max | count | none | Elements of the largest menu with its included files |
| depth_max | count | none | Deepest nesting of elements |
| element_name | id | none | Name of an element or attribute as the files write it |
| uses | count | none | How often that name occurs, and in how many files |
| element_role | enum | none | object, trait, operator, include, unknown |
| content_kind | enum | none | number, entity, text, operators, empty |
| entity_name | id | none | Name of an entity, with its count |
| src_form | enum | none | name, me, parent, sibling, child, screen, io, other |
| includes_depth | count | none | Files inside files, deepest chain |
| templates | count | none | Templates for each menu |
| pictures_named | count | none | Different pictures that the files name, and how many of them exist |
| picture_shape | float | ratio | Width by height of the pictures of the first screen and of loading, with the count for each |
| models_named | count | none | Menus that name a model |
| sounds_named | count | none | Traits that name a sound |
| not_well_formed | count | none | Files that a strict reader of XML refuses, with the kind of fault as enum |
| tile_name | id | none | For each object element of each menu: its name, with the names of the elements it lies in. This list is the input of request menu-bound-traits and stays in the private store |
| tile_id | int | none | The number in its id trait, when it has one |
| tile_depth | count | none | How deep it lies below the menu |
| tile_own_traits | count | none | Traits of the file's own that it has, with their names as id |

## Expected

The same names in both games; every name is an object, a trait, an operator or an include; zero files refused; the files of both games in one equal to those of New Vegas except for a few. A name that the spec does not have yet is a finding that the spec takes up, not a failure.

## Proved wrong by

An element that is none of the four roles; a file that a strict reader refuses; a menu above the limit; a name that only one of the two games uses for a menu that both have; files of both games in one that are those of Fallout 3.

## Result

Partly supported. Read as data on 2026-12-27 from the unchanged archives, twice with the same numbers, comments left out and no text written down. An installation of both games in one was not there. The rows of the table above that are not in this one were not counted.

| What | New Vegas | Fallout 3 |
| --- | --- | --- |
| files | 121 | 99 |
| file_bytes_max | 79,019 | 49,852 |
| not_well_formed | 11: 5 with an element closed out of order, 6 with a mark that is none | 5: 3 and 2 |
| elements_max, with the files that are put in | 5,914 | 6,693 |
| Files put in | 433 times | 324 times |
| templates | 70 | 74 |
| Files with a model | 2 | 3 |
| element_name | 457, of which 13 are not in Fallout 3 | 476, of which 32 are not in New Vegas |
| entity_name | 245 | 188 |
| src_form beyond the tutorial | grandparent 46, globals 180, strings 10, a slip of the hand 1 | 37, 141, 10, 1 |
| io, and how often the menu of the file has that property | 121, 111 | 113, 106 |
| screen, which property | width 83, height 76, cropx 40, cropy 54, resolutionconverter 1 | 53, 48, 29, 43, 1 |
| Operators beyond the tutorial | mult 120, floor 8, ceil 5, abs 2, round 1; ref 141, all in the properties for the four directions and the buttons | 84, 8, 5, 2, 1; ref 105 |
| Slips of the hand in operators | onlynotif 3 | 3 |
| brightness | 143 in 45 files | 120 in 39 |
| Sides that are copied or added, and compared | 8 and 28 | 8 and 28 |
| zoom with the word scale | 146 | 91 |
| Words for a colour | hudmain 71, hudalt 3, terminal 4, pipboy 7, mainmenu 2, nosystemcolor 10, system 5, main 1 | 49, 3, 4, 5, 2, 9, 5, 1 |
| Lists that put in the shared list, and templates that put in its row | 37 and 28 | 30 and 23 |
| tile_id in the file of the first screen | 26, 24 of them with the same name in both games | 24 |

Not as expected: 16 files that a strict reader refuses, seven operators and three forms of src that no page has, and names that only one game uses. The claims C45 to C57 of [menu-files](../menus/menu-files.md) take them up, except for ref, which this engine does not read: the directions of its menus follow from where the parts stand.
