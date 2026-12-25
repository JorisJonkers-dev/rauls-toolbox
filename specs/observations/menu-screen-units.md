---
id: menu-screen-units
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

# Observation: the size of the screen in the units of menu files

## Question

How wide and how high is the screen in the units that menu files use, at different sizes and shapes of the picture?

## Hypothesis

The height is the same number at every size, and the width is that number times the shape of the picture.

## Tried above

- rung 1: the page of the function that reads a value of the screen says that the interface has a width and a height of its own that differ from the real size, and that one value converts between them. It gives no numbers.

## Inputs

The unchanged New Vegas with xNVSE and the extension that has the documented function for a value of the screen; Fallout 3 only if an extension with such a function exists for it. In the console, at the first screen: the function for each of its documented values. Repeated at five sizes of the picture: two of the shape 16:9, and one each of 4:3, 16:10 and 21:9.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| picture_width | int | pixels | Real width of the picture |
| picture_height | int | pixels | Real height of the picture |
| ui_width | float | menu units | Width that the function reports for the interface |
| ui_height | float | menu units | Height that the function reports for the interface |
| converter | float | none | The value that converts between the two |

## Expected

The same height in all five rows; a width that is the height times the shape; a converter that is the real height by the height of the interface.

## Proved wrong by

A height that changes with the size; a width that is the same for 4:3 and 16:9.

## Result
