---
id: nif-solid-material
spec: nif/solid-shapes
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

# Observation: which of several materials counts

## Question

Which material does the game report for a box that stands in a turned shape in a list, when each has its own?

## Hypothesis

That of the box.

## Tried above

- rung 1: the description warns of wrong sounds with lists and does not say which material wins (spec C23).
- rung 2: the files have all three numbers and not which one the game takes.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN. No other mod. The mesh is made by code of this project, with names of its own, and a plugin of the project places it, without a turn, on the flat floor of an empty room of its own. All bodies are on layer 1, fixed and without a weight. It has a list with the material 3 (glass). In the list are a box, a turned shape that moves a second box by 600 units along X, and one that moves a third by 600 units along Y and turns it by a quarter. The turned shapes have the material 9 (wood) and all boxes 5 (metal). A second mesh has one box with 5 and nothing around it. Let a person stand on each and read [GetGroundMaterial](https://geckwiki.com/index.php?title=GetGroundMaterial&oldid=40255), which by its page gives 3 for glass, 4 for metal and 5 for wood. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| place | enum | none | Which of the four boxes |
| material | enum | none | The number that the function gives |

## Expected

4 everywhere.

## Proved wrong by

Another number on a box of the first mesh. When the box alone does not give 4, the numbers of the page do not hold and the run says nothing.

## Result

Not run yet.
