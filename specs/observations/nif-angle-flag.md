---
id: nif-angle-flag
spec: nif/surfaces
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-28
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

# Observation: when the alpha of a shape without light changes with the angle

## Question

Does bit 6 of the first flags of a shader say whether the angle counts at which a shape without light is seen?

## Hypothesis

With the bit the alpha goes from the first number of the file to the second one between its two angles. Without the bit it stays the same.

## Tried above

- rung 1: the description of the format has a name for no use (spec C53).
- rung 2: the files have the bit mostly where the angles are not the usual ones, and hardly ever for signs and screens. They do not say what the game does with it.

## Inputs

The original without any mod. The mesh is made by code of this project, with a texture of its own, and a plugin of the project places it in the middle of an empty room of its own that has no light at all. It has four white squares of 40 units side by side, without light, mixed by their alpha, in one plane, and seen from both sides. All have an alpha of 1 and no colours of the vertices. The squares are: angles 1 and 0 without the bit; angles 1 and 0 with it; angles 0.9 and 0.3 without it; angles 0.9 and 0.3 with it. The alpha is 1 at the first angle and 0 at the second one. The camera is 200 units away and looks at the middle of the square, once straight at it and once so that the way to the camera and the front of the square have an angle of 75 degrees, with a cosine of 0.26. The colour is read from the screen in a local session, at the middle of each square, as three numbers from 0 to 255 whose largest is recorded. Keep no picture. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| square | int | none | Which of the four |
| bit | bool | none | Whether bit 6 of the first flags is set |
| angles | enum | none | usual or own |
| from_the_side | bool | none | Whether it is seen at 75 degrees |
| brightness | int | none | From 0 to 255 |

## Expected

Straight on all four are brighter than 250. From the side the squares 1 and 3 are as bright as straight on, within 5. The second one has between 40 and 90, and the fourth one at most 5.

## Proved wrong by

From the side the first or the third square is darker than 200, or the second or the fourth one is brighter than 200.

## Result

Not run yet.
