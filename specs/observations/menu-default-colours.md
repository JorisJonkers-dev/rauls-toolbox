---
id: menu-default-colours
spec: menus/menu-files
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-25
game: the owner's New Vegas and Fallout 3 folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: lane-report-settings-files
runs: 2
reproduced-by: none
---

# Observation: the five colours of the interface as shipped

## Question

Which red, green and blue do the five colours of the interface have in a new installation of New Vegas and of Fallout 3, where are they kept, and which fixed colours does the page of the settings offer?

## Hypothesis

The colours are five settings of the settings file of the game, each one number that packs red, green, blue and how solid. In New Vegas the display, the wrist computer and the first screen are amber; in Fallout 3 they are green; the colour of computers is green in both.

## Tried above

- rung 1: the pages of the script functions name the five colours and read them as three numbers; the page on the colour of a loading text gives one example for New Vegas. No saved page gives the defaults or the name of the settings.

## Inputs

The settings files that an unchanged New Vegas and Fallout 3 ship and write on the first start, read as data with `nvdata-ini`: every setting whose value changes when the colour of the display or of the wrist computer is changed in the settings of the game, and the settings that name the fonts. For the fixed colours of the page: the values of those settings after each choice.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| colour_slot | enum | none | 1 display main, 2 display second, 3 computer, 4 wrist computer, 5 first screen and pause |
| red | int | 0 to 255 | Red as shipped |
| green | int | 0 to 255 | Green as shipped |
| blue | int | 0 to 255 | Blue as shipped |
| solid | int | 0 to 255 | How solid, when the setting holds it |
| fixed_choices | count | none | Fixed colours that the page of the settings offers for the display and for the wrist computer |
| choice_rgb | int | 0 to 255 | Red, green and blue of each fixed choice |
| font_settings | count | none | Settings that name a font file |

## Expected

Five colours in each game; amber with more red than green and little blue for New Vegas, green for Fallout 3; a handful of fixed choices; eight settings for fonts.

## Proved wrong by

Fewer or more than five colours; the same colours in both games; no setting that follows the choice of the page.

## Result

In part supported. The settings file that each game ships, from which it writes the player's own on the first start, was read as data on 2026-12-27, twice with the same numbers. Both games have the same ones, each colour as three settings for red, green and blue:

| Colour | Red, green, blue |
| --- | --- |
| First screen and pause | 199, 255, 165 |
| Computers | 33, 231, 121 |
| Second colour of the display | 255, 67, 42 |
| Display, wrist computer, and one more for the system | 26, 255, 128 |

- uHUDColor and uPipboyColor (C42) are in neither shipped file. So the amber of New Vegas comes from the program or from the file that it writes.
- Fallout 3 lists eight fonts and New Vegas nine, as C43 has it.
- Not answered: the fixed colours that the page of the settings offers, and whether the first screen of New Vegas has the pale green of its file or the colour of the display. Both need the running game. This engine takes the colour of the display there.
