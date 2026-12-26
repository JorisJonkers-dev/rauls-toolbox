---
id: wind-model-counts
spec: nif/solid-shapes
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: how many models say that they swing in the wind, and by what

## Question

How many models of the two games have a sign that they move in the wind, which sign is it, and do the joints and the wind number of their bodies fit claims C41, C43 and C44 of the spec?

## Hypothesis

Few models have a sign, so most flags and signs need a mark. The two points of a joint are at one place, and the wind number is 0 or 1.

## Tried above

- rung 1: the description of the format has the materials, the joints and the number for the wind. It does not say which of two pairs of bodies counts when a joint stands in another (C41), in which unit the points of a joint are (C43), nor what other numbers for the wind mean (C44). No page says how many models use any of them.

## Inputs

Run `cargo xtask game-data` on a machine that has the games, as [the page of the lane](../../docs/features/game-data-lane.md) says, and take the report on every original file. It reads each model with `nvdata-nif`, asks the rule of `nvsim-scenery` what moves in it, and prints counts under fixed words: no name of a file or of a thing in it, and none of its bytes. The rule looks at the names of the file and of its parts for some plain English words, and the report says which of these words it was.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| what moves in the wind | count | models | Models by the answer of the rule: bush, tree, cloth, hanging, line, own movement, still |
| why it does or does not | count | models | The same models by the reason of the answer |
| a word in a name | count | models | Models whose answer comes from a word, by that word |
| a solid part of cloth | count | bodies | Bodies with the material cloth, by whether they stay or can be pushed |
| the wind number of a body (C44) | count | bodies | 0, 1 or another number, and for 1 whether the body stays or can be pushed |
| a joint | count | joints | By its kind |
| the points of a joint (C43) | count | joints | Joints other than springs whose two points are less than a unit from each other, or farther |
| a movement of its own | count | models | Models by the kind of controller that moves something in them |

## Expected

Nearly all joints have both points at one place. Nearly all wind numbers are 0 or 1. The other rows are only counted: nothing public says what they should be.

## Proved wrong by

Many joints with their points apart: then the unit is another one, or the inner pair of bodies counts. Many wind numbers above 1: then it is a set of flags and not yes or no.

## Result

Not run yet.
