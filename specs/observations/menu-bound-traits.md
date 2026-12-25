---
id: menu-bound-traits
spec: menus/menu-files
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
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

# Observation: which ids and traits of a menu the program fills

## Question

For one menu at a time: which tiles does the program address, by which id, and which of their traits does it set to which kind of value when the state of the menu changes?

## Hypothesis

The program addresses a tile by the number in its id trait, sets the text of text tiles and a few numbered traits of the file's own, and makes one row from a template for each entry of a list.

## Tried above

- rung 1: the tutorial says that the program finds tiles by id and fills traits, and names no id of any menu. The pages of the functions for menus show how a script reads and sets a trait by a path.
- rung 2: request menu-folder-inventory lists the ids and the traits of each menu file; which of them the program fills is not in the file.

## Inputs

The unchanged New Vegas with xNVSE and the extension that has the documented functions for reading a trait by its path, for Fallout 3 the same where such functions exist, and an installation of both games in one for the menus whose files differ from those of New Vegas by request menu-folder-inventory. For the menu in question: from request menu-folder-inventory the paths of all tiles with an id and of all numbered traits of the file's own. A script of the test reads every such trait once each frame into a table while a person does one thing at a time in the menu: opens it, moves the focus one entry, changes one value, leaves. Recorded is which trait changed after which act and to which kind of value. The content of a text is not recorded, only that it changed and how many letters it has. One file of results for each menu and game; the menus in the order of the groups of the design.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3, both-in-one |
| menu_number | int | none | Number of the menu |
| tile_id | int | none | The id of the tile |
| tile_path_depth | count | none | How deep the tile lies below the menu |
| trait_name | id | none | Name of the trait as the file writes it |
| act | enum | none | open, focus moves, value changes, row added, page changes, leave, time passes |
| changed | bool | none | The trait changed after the act |
| value_kind | enum | none | number, text, true or false |
| value | float | none | The new value, when it is a number |
| letters | count | none | Length of the new value, when it is a text |
| rows_made | count | none | Tiles that appear under a list after the act |
| clicked_by_program | bool | none | The act set the trait for a click on this tile |

## Expected

A small set of ids for each menu that changes with the acts; one new group of tiles for each row of a list.

## Proved wrong by

No trait that changes with the focus; rows of a list that are in the file from the start and are only shown and hidden.

## Result
