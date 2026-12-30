---
id: nif-surface-without-shader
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

# Observation: shapes without a shader

## Question

Does the game draw a shape that has no shader property, and does it matter whether its `NiTexturingProperty` names a texture?

## Hypothesis

It draws neither of them (spec C53).

## Tried above

- rung 1: no page that was read says it (spec C53).
- rung 2: 1,188 shapes have no shader. 33 of them have such a property, and 19 of these name a texture of the game. Drawn with it, one spoils a door that stands 602 times, and others are girders and sheets that fit into their model. So the files do not decide it.

## Inputs

Make a model by code with four squares of one metre beside each other. The first has a shader for light with a texture of one colour. The second has no shader and a `NiTexturingProperty` with the same texture. The third has a material alone. The fourth has a `NiTexturingProperty` whose picture is no file. Put it into an empty room with one lamp, and look at it from three metres. Then look at two models of the game that have such a texture: a door with such a piece in the middle of its leaf, and a curve of a rail on pillars with such girders between them. Write down whether the piece and the girders are there.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| root | enum | none | Which of the two games was running |
| shape | enum | none | Which of the four squares, the piece of the door or the girders; one row for each |
| is_seen | enum | none | Whether anything is there: yes or no |
| colour | enum | none | That of the texture, white, or another one |
| is_lit | enum | none | Whether it gets dark when the lamp goes out |

## Expected

Only the first square is seen, and neither the piece nor the girders.

## Proved wrong by

Any of the others that is seen. If it is the second square and not the third, the texture is what decides.

## Result

Not run yet.
