---
id: menu-layout-display-while-playing
spec: menus/display-while-playing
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

# Observation: the places of the display while playing, of targeting and of the wheel for a companion

## Question

Where on the screen do the parts of the display while playing stand in both games, and where those of targeting and of the wheel for a companion?

## Hypothesis

As the claims of the spec with the tag hypothesis say: health and the compass in the lower left corner, action points, the state of the weapon and the ammunition in the lower right corner, messages in the upper left corner, the line for what can be used below the middle, the health of an enemy above the lower edge in the middle.

## Tried above

- rung 1: the manuals name the parts and show them in a picture that is not described here; the page of the function for the parts of the display lists 17 parts without places.

## Inputs

The unchanged game, once New Vegas and once Fallout 3, in a window or on a screen whose size in pixels is known, with the settings as shipped and the size of the picture at 16:9. A person can answer this in minutes for each menu: with a ruler on the own screen, or by counting pixels in a picture of the screen that stays on the own machine and is never attached anywhere. A place is written as a share of the screen in percent: its left edge and its width as shares of the width of the screen, its top edge and its height as shares of its height. An entry is named by the plain word that the spec uses for it, never by what the screen says. In play with a weapon drawn, facing a thing that can be taken, then a person, then an enemy; then while sneaking, under water, with radiation and with a message on the screen; then in targeting with one enemy; then with the wheel for a companion open (New Vegas). Each part of the display is one row.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| part | enum | none | The 17 parts by their place in the documented list, then: ammunition, state of the weapon, shield for damage, the line for what can be used, a part of targeting, an order of the wheel |
| left | float | percent of width | Left edge |
| top | float | percent of height | Top edge |
| width | float | percent of width | Width |
| height | float | percent of height | Height |
| anchor | enum | none | The corner or edge of the screen that the part keeps its distance to when the shape of the picture changes, found at 4:3 and 16:9 |
| ticks | count | none | Marks of a bar, where it has marks |
| shown_when | enum | none | always, weapon drawn, sneaking, under water, radiation, enemy in sight, hurt |
| colour_slot | enum | none | Which of the five colours of the interface the part follows when each is changed in turn |
| claim | id | none | A hypothesis of the spec, as its file and number |
| clause_holds | bool | none | For each clause of that claim that is not a place (a colour, a shape, when a part shows, what a setting does): whether it holds |
| orders | count | none | Orders of the wheel |
| order_place | order | none | Place of an order on the wheel, clockwise from the top |

## Expected

The corners that the claims name; eight orders on the wheel.

## Proved wrong by

Health at the right or the top; the compass apart from health; a wheel with another number of orders.

## Result
