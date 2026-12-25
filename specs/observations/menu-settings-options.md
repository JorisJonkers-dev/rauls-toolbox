---
id: menu-settings-options
spec: menus/start-pause-settings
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

# Observation: every option of every page of the settings

## Question

Which options does each page of the settings of New Vegas and of Fallout 3 have, in which order, of which kind, with how many values and with which default?

## Hypothesis

Four pages in both games. The pages hold the options that the manuals name, and beside them a switch for the crosshair, two kinds of subtitles, and sliders for the loudness of effects, steps, voices and music. The size and the quality of the picture are not among them.

## Tried above

- rung 1: the manuals name the pages and a part of their options, without defaults except for two. The pages of PCGamingWiki on both games refuse automated readers and are asked for in the design page.

## Inputs

A new installation of the unchanged game with settings files that it has just written, once New Vegas and once Fallout 3, and the same from the pause inside a game. For each page of the settings, from top to bottom: each option as a row of the table. An option is named by its place on the page and by a plain word for what it changes when that is plain from the manual; the word on the screen is not written down. For a slider: its value as a share of its length as shipped, and the number of steps from one end to the other with the arrow keys. For a choice: the number of its values and the place of the one shipped. Then the same in the program that sets the picture before the game starts.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| page | enum | none | 1 play, 2 display, 3 sound, 4 controls, 5 the program before the game |
| place | order | none | Place of the option on its page, from the top |
| kind | enum | none | slider, switch, choice, key, button, page |
| values | count | none | Values of a choice, or steps of a slider |
| default_place | int | none | Place of the value as shipped, from 1; for a switch 0 off, 1 on |
| default_share | float | percent | For a slider: the value as shipped as a share of its length |
| greyed_at_start | bool | none | The option cannot be changed from the first screen |
| differs_in_pause | bool | none | The page from the pause shows this option differently |
| actions | count | none | Rows of the list of actions on the page for controls |

## Expected

Four pages inside each game, and the program before the game as a fifth set of rows; each option that the manuals name at some place; the three switches for saving on in New Vegas; five steps of difficulty.

## Proved wrong by

A fifth page inside the game; an option that the manuals name and that no page has; an option for the size of the picture inside the game.

## Result
