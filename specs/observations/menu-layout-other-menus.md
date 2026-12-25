---
id: menu-layout-other-menus
spec: menus/things-and-trade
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

# Observation: the places in the menus for things, talk, the character, locks, computers and games

## Question

Where on the screen do the parts of the remaining menus stand in both games?

## Hypothesis

As the claims with the tag hypothesis say in the specs things-and-trade, talk-read-wait, character and locks-computers-games: in a container and in trade the player's things at the left and the other's at the right; in a conversation the answers in the lower third; a book or a note in the middle; the box for waiting in the middle with one slider.

## Tried above

- rung 1: the manuals name the two sides of a container and of trade, the keys, and what the screens of locks, computers and games are for, without places.

## Inputs

The unchanged game, once New Vegas and once Fallout 3, in a window or on a screen whose size in pixels is known, with the settings as shipped and the size of the picture at 16:9. A person can answer this in minutes for each menu: with a ruler on the own screen, or by counting pixels in a picture of the screen that stays on the own machine and is never attached anywhere. A place is written as a share of the screen in percent: its left edge and its width as shares of the width of the screen, its top edge and its height as shares of its height. An entry is named by the plain word that the spec uses for it, never by what the screen says. One menu after the other: a container with 20 things on both sides; trade; the box for a number; repair by a merchant; a bench for recipes; a conversation with four answers; a book or note; the box for waiting; each page of making a character; each page of rising a level; a lock; a computer and its word game; each game of chance (New Vegas). Each part is one row.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| menu_number | int | none | Number of the menu |
| part | enum | none | list of the player, list of the other, row, filter, facts of a row, total, title, text, answer, slider, button, prompt for a key, picture, figure, the lock, the screen of the computer, the table of a game |
| part_order | order | none | Place among its like, from the top or the left |
| left | float | percent of width | Left edge |
| top | float | percent of height | Top edge |
| width | float | percent of width | Width |
| height | float | percent of height | Height |
| letter_height | float | percent of height | Height of a capital letter |
| rows_shown | count | none | Rows or answers seen at once |
| filters | count | none | Filters of a list |
| world_seen | enum | none | hidden, darker, as in play |
| claim | id | none | A hypothesis of one of the four specs, as its file and number |
| clause_holds | bool | none | For each clause of that claim that is not a place, and for each claim on what an act does in these menus: whether it holds |

## Expected

The player's list at the left in container and trade; six filters; answers below the middle.

## Proved wrong by

The player's list at the right; answers in the upper half; a container that hides the world wholly.

## Result
