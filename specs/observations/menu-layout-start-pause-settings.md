---
id: menu-layout-start-pause-settings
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

# Observation: the places on the first screen, the pause, the lists of saves, the settings, a box and a loading screen

## Question

Where on the screen do the parts of these menus stand in both games, in which order are their entries, and what do the first screen and a loading screen do over time?

## Hypothesis

As the claims of the spec with the tag hypothesis say: a column of bare lines of text in the right third and the lower half for the first screen and the pause; a list of saves in the right half with its picture left of it; a page of the settings as rows in the left two thirds; a box in the middle, about a third of the screen wide; on a loading screen the text in the lower third and the wheel in a lower corner.

## Tried above

- rung 1: the manuals give the entries of the first screen in their order and no places. No saved page gives a place.
- rung 2: the places are in the menu files of the player as values that follow each other; request menu-folder-inventory does not work them out, and group M4 of the design will.

## Inputs

The unchanged game, once New Vegas and once Fallout 3, in a window or on a screen whose size in pixels is known, with the settings as shipped and the size of the picture at 16:9. A person can answer this in minutes for each menu: with a ruler on the own screen, or by counting pixels in a picture of the screen that stays on the own machine and is never attached anywhere. A place is written as a share of the screen in percent: its left edge and its width as shares of the width of the screen, its top edge and its height as shares of its height. An entry is named by the plain word that the spec uses for it, never by what the screen says. Menus: the first screen with and without a saved game; the pause; the page for loading and the page for saving with at least 12 saves; each page of the settings; a box with a question (the one before the program ends); a loading screen of a long loading. For the first screen and a loading screen also: how many seconds a picture stays, how many different pictures show in three minutes, whether one fades into the next, where the wheel and the bar for the level are, and whether music plays and starts again.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| menu | enum | none | first screen, pause, load, save, settings page 1 to 4, box, loading |
| part | enum | none | entry, list, row, picture of a save, facts of a save, title, text, button, slider, value, wheel, bar, name of the game, frame |
| part_order | order | none | Place of an entry among its like, from the top |
| left | float | percent of width | Left edge |
| top | float | percent of height | Top edge |
| width | float | percent of width | Width |
| height | float | percent of height | Height |
| letter_height | float | percent of height | Height of a capital letter of the part |
| set | enum | none | left, middle, right |
| has_frame | bool | none | The part has a frame or a fill of its own |
| focus_mark | enum | none | brighter, frame, fill, arrow, none |
| rows_shown | count | none | Rows of a list that are seen at once |
| claim | id | none | A hypothesis of the spec, as its file and number |
| clause_holds | bool | none | For each clause of that claim that is not a place (a frame, a colour, a mark, how a text is set, what is seen behind, what a key does): whether it holds |
| picture_in_marked | bool | none | The texture of a picture behind the first screen is named by a loading screen record with the mark for the first screen, by the name of the file |
| picture_seconds | duration | seconds | How long a picture stays |
| pictures_seen | count | none | Different pictures in three minutes |
| fades | bool | none | A picture fades into the next |
| music_repeats | bool | none | The music starts again when it ends |
| entry_missing_without_save | bool | none | The entry that goes on is not there without a saved game |

## Expected

The shares that the claims give, within 5 percent of the height of the screen; more than one picture at the first screen of Fallout 3 and one at that of New Vegas.

## Proved wrong by

The entries of the first screen in the left half or in the upper half; a box that fills the screen; several pictures at the first screen of New Vegas.

## Result
