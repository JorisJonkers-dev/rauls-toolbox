---
id: menu-layout-wrist-computer
spec: menus/wrist-computer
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

# Observation: the places on every page of the wrist computer

## Question

Where on the screen do the parts of each page of the wrist computer stand in both games, how much of the screen does its own screen fill, and in which order are its sections, pages and rows?

## Hypothesis

As the claims of the spec with the tag hypothesis say: the screen of the device fills the middle of the picture; three sections are chosen at its lower edge and the pages of a section in a row below its upper edge; a list stands at the left and the facts of the row with the focus at the right; a line with figures of the character runs along the upper edge.

## Tried above

- rung 1: the manuals name the sections, the pages, what a list shows and the keys, without places.

## Inputs

The unchanged game, once New Vegas and once Fallout 3, in a window or on a screen whose size in pixels is known, with the settings as shipped and the size of the picture at 16:9. A person can answer this in minutes for each menu: with a ruler on the own screen, or by counting pixels in a picture of the screen that stays on the own machine and is never attached anywhere. A place is written as a share of the screen in percent: its left edge and its width as shares of the width of the screen, its top edge and its height as shares of its height. An entry is named by the plain word that the spec uses for it, never by what the screen says. With a character who has at least 20 things of each kind, 5 quests, 5 notes and 3 radio stations: every page of each of the three sections, the map of the place and of the world, and the pages for repair and for the parts of a weapon (New Vegas). The edge of the screen of the device is one part of its own.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| section | enum | none | 1 figures, 2 things, 3 facts |
| page | order | none | Place of the page in its section, from the left |
| part | enum | none | screen of the device, chooser of sections, chooser of pages, list, row, facts of a row, picture of a thing, figure of the body, line of figures, title, map, prompt for a key |
| left | float | percent of width | Left edge |
| top | float | percent of height | Top edge |
| width | float | percent of width | Width |
| height | float | percent of height | Height |
| letter_height | float | percent of height | Height of a capital letter |
| rows_shown | count | none | Rows of a list that are seen at once |
| figures | count | none | Figures in the line at the upper edge, and in the facts of a row |
| figure_order | order | none | Place of a figure, from the left; the figure is named by the word of the spec |
| focus_mark | enum | none | brighter, frame, fill, none |
| prompts | count | none | Prompts for keys at the lower edge |
| colour_slot | enum | none | Which of the five colours of the interface the screen of the device follows when each is changed in turn |
| worn_mark | bool | none | A thing that is worn has a mark in its row |
| piles_joined | bool | none | Several things of one kind are one row with their number |
| claim | id | none | A hypothesis of the spec, as its file and number |
| clause_holds | bool | none | For each clause of that claim that is not a place, and for each claim on what a key or an act does on these pages (a repair uses a thing up, the way to a target is drawn): whether it holds |

## Expected

Three sections and five pages in each, in the order of the spec; lists at the left.

## Proved wrong by

A list at the right; another number of pages in a section; the chooser of sections at the top.

## Result
