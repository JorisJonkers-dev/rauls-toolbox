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

# Observation: the size of the screen in the units of menu files, and two questions to the evaluator

## Question

How wide and how high is the screen in the units that menu files use, at different sizes and shapes of the picture?

## Hypothesis

The height is the same number at every size, and the width is that number times the shape of the picture.

## Tried above

- rung 1: the page of the function that reads a value of the screen says that the interface has a width and a height of its own that differ from the real size, and that one value converts between them. It gives no numbers.

## Inputs

The unchanged New Vegas with xNVSE and the extension that has the documented function for a value of the screen; Fallout 3 only if an extension with such a function exists for it. In the console, at the first screen: the function for each of its documented values. Repeated at five sizes of the picture: two of the shape 16:9, and one each of 4:3, 16:10 and 21:9. Then, with the documented function that puts a piece of XML into an open menu, three made-up pieces, each written for this test and holding nothing of the game: one with two properties that each add 1 to the other, read after 1 frame and after 60; one with a property that is the result of a comparison that holds, read once; one with an element that is shown only if its mouseover holds, looked at with the pointer on it and off it; and one with an element whose visible a script sets to 0, to 1 and to 2 in turn.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| picture_width | int | pixels | Real width of the picture |
| picture_height | int | pixels | Real height of the picture |
| ui_width | float | menu units | Width that the function reports for the interface |
| ui_height | float | menu units | Height that the function reports for the interface |
| converter | float | none | The value that converts between the two |
| game_hangs | bool | none | The game hangs or closes on the piece with the circle |
| circle_after_1 | float | none | Value of the first property of the circle after one frame |
| circle_after_60 | float | none | The same after 60 frames |
| comparison_true | float | none | What a comparison that holds reads as |
| shown_under_pointer | bool | none | The element that asks for mouseover is seen with the pointer on it |
| shown_without_pointer | bool | none | The same with the pointer off it |
| visible_number | int | none | The number that the script set visible to: 0, 1, 2 |
| seen | bool | none | The element is seen with that number |

## Expected

The same height in all five rows; a width that is the height times the shape; a converter that is the real height by the height of the interface. No hang, the same value of the circle after 1 and after 60 frames, 2 for the comparison, the element seen only under the pointer, and the last element seen with 1 and 2 and hidden with 0.

## Proved wrong by

A height that changes with the size; a width that is the same for 4:3 and 16:9. For the evaluator: a hang, a value that still grows, a comparison that reads as 1, or an element that stays hidden under the pointer.

## Result
