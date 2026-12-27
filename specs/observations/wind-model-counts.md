---
id: wind-model-counts
spec: nif/solid-shapes
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-26
game: the owner's New Vegas and Fallout 3 data folders with their add-ons, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: a program outside the repository that asks the same rule about every model, and also reads which records name it
runs: 2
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

Run on 2026-12-27 over every model in the archives of both games: 20,542 of New Vegas and 17,163 of Fallout 3. Records of the plugins place 9,571 and 9,420 of them in the world. 22 and 10 of them do not read as a figure. There were two runs, because the first one showed that three signs of the rule were wrong. The numbers below are models, and those of the second run count with the rule as it is now.

**The first run changed the rule.** "Placed" means that a record of a plugin places the model in the world. Whether a model is a plant was judged by the folder that it is in, because the games have folders for plants and for trees.

| Sign | First run, placed models | What was wrong | Now |
| --- | --- | --- | --- |
| A surface with holes in several directions and nothing hard is a plant; so is one around a narrow trunk of wood | 323 in New Vegas and 264 in Fallout 3, of which 92 and 26 are in a folder for plants | The others are mostly gratings, wires, letters of signs and torn walls | A word for a plant has to be in a name too: 114 and 42 with the trees of the next row, of which 105 and 39 are in such a folder |
| A tree has leaves | 15 models of dead trees and stumps, which stand in Fallout 3 at 34,829 places, stayed still | A solid in the layer of the trees says enough when the model stands | They sway, except for the stumps and roots |
| A flat part at a solid of cloth is cloth | 76 and 43 | Most of them were walls beside a carpet or papered rooms | A sheet of about the size of a thin solid: 30 and 24. Seven or eight in each game are still no loose cloth, by their size and the names of their pictures: papered walls and framed papers among others |

**What moves, second run:**

| Answer | New Vegas | Fallout 3 |
| --- | --- | --- |
| Own movement | 1,921 | 1,216 |
| Bush | 197 | 17 |
| Tree | 61 | 29 |
| Cloth, by its solid | 32 | 26 |
| Cloth, by a word | 30 | 28 |
| Hanging, by a word | 26 | 19 |
| Hanging, by a joint | 1 | 1 |
| Line, by a word | 13 | 19 |
| Named by a grass record | 18 | 14 |
| Still | 18,221 | 15,784 |

So the hypothesis holds that few models have a sign: one in a hundred moves by the rule, and joints say next to nothing. The words that counted most were tree, plant, hanging, tent, cable, curtain, flag and wire.

**The number for the wind (C44):** 33,697 bodies have 0 and 10 have 1. None has another number. They are on furniture, on a swing in a playground, on chains and on loose brush, and on no flag, so the number is no use as a sign.

**The points of a joint (C43):** without the springs, 324 of 350 joints in New Vegas and 311 of 336 in Fallout 3 have both points less than a unit from each other, and all but two of the rest less than 20. That fits the unit of the physics. No file has a chain of balls (`bhkBallSocketConstraintChain`), so its order is still open.

**Joints that contain another one (C41):** 129 and 60 give way, and one in each game breaks. All of them read to their end. Whether their outer or their inner pair of bodies counts was not looked at.

**The report of this repository**, run on the same day over both games, gives the same numbers for trees, cloth, what hangs, lines and the points of joints. It counts a model again for each archive that has it, 20,723 in New Vegas, and it does not know the records, so the grass is among its bushes.

No list of what should move exists, so this says how often the rule answers, and not how often it is right.
