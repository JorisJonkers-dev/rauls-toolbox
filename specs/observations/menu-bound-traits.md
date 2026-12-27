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
- rung 2, on 2026-12-27: for the first screen, the pause and the settings the tiles were guessed from the files of both games: from the ids, from which list stands where, from the values that a tile reads and that nothing in the file gives, and from the name of a trait (claims C49, C52 and C56). The three menus are drawn with these guesses and look whole. That they are the tiles that the program fills is still a hypothesis that this request measures.

## Inputs

The unchanged New Vegas with xNVSE and the extension that has the documented functions for reading a trait by its path, for Fallout 3 the same where such functions exist, and an installation of both games in one for the menus whose files differ from those of New Vegas by request menu-folder-inventory. For the menu in question: from request menu-folder-inventory the paths of all tiles with an id and of all numbered traits of the file's own. A script of the test reads every such trait once each frame into a table while a person does one thing at a time in the menu: opens it, moves the focus one entry, changes one value, leaves. Recorded is which trait changed after which act and to which kind of value. The content of a text is not recorded, only that it changed and how many letters it has. One file of results for each menu and game; the menus in the order of the groups of the design.

The first menus are the first screen, the pause and the settings, because the engine has everything for them but this answer. For each of their parts the engine needs the tile, by its id or its path below the menu, and the traits that its text and its value go into. The parts are those in `engine/crates/nvengine-ui/src/bindings/<game>/{start,pause,settings}.toml`, and each part there without a tile is one that is asked for here:

- the first screen and the pause: the name, each entry, and what of the two menus is seen or hidden when one file serves both;
- the settings: the names of the pages, the way back, the sentence about an option, the tile into which the rows of a page go, and for a row with a word, a number, a key and a heading the template that it is made from, with the traits of its name and its value.

What menu mods add to the format of a menu file matters here too, because a menu of a mod is shown as its maker meant it. The public pages known so far, none of which gives the details:

- <https://portmod.gitlab.io/fallout-nv/ui/uio/> on User Interface Organizer says that it manages the extensions of the interface that several mods add, and not how: neither a folder nor a file name. The page of that mod, <https://www.nexusmods.com/newvegas/mods/57174>, is said to have its documentation. It was not opened here; a person has to save it.
- A web search on 2026-12-26 shows a page of a mod that names `menus/prefabs/includes_StartMenu.xml` beside the file of the first screen. So mods seem to share one piece that the menu puts in `[hypothesis]`; the page itself was not opened.
- <https://cs.uesp.net/wiki/Oblivion_XML_Reference> describes the format of an older game that this one grew from.

For each mod that a player has, recorded are the names of the traits, the operators and the entities that neither the unchanged files nor the tutorial have, and the folders that its includes count from. They are read from the menu files of the mod as data, never from its program.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3, both-in-one |
| menu_number | int | none | Number of the menu |
| part | id | none | The part of the menu of the engine that the tile is, by its name in the file of bindings, when it is one |
| tile_id | int | none | The id of the tile |
| tile_path_depth | count | none | How deep the tile lies below the menu |
| trait_name | id | none | Name of the trait as the file writes it |
| act | enum | none | open, focus moves, value changes, row added, page changes, leave, time passes |
| changed | bool | none | The trait changed after the act |
| value_kind | enum | none | number, text, true or false |
| value | float | none | The new value, when it is a number |
| letters | count | none | Length of the new value, when it is a text |
| template | id | none | Name of the template that a new row is made from, when one is |
| new_trait | id | none | Name of a trait, an operator or an entity that only the menu files of a mod have |
| include_folder | id | none | Folder that the path of an include of a mod counts from |
| rows_made | count | none | Tiles that appear under a list after the act |
| clicked_by_program | bool | none | The act set the trait for a click on this tile |

## Expected

A small set of ids for each menu that changes with the acts; one new group of tiles for each row of a list.

## Proved wrong by

No trait that changes with the focus; rows of a list that are in the file from the start and are only shown and hidden.

## Result
