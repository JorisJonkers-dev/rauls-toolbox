---
id: person-files-counted
spec: actors/looks-of-a-person
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas with all add-ons and Fallout 3 with all add-ons, edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: lane-report-game-data-observed
runs: 2
reproduced-by: none
---

# Observation: what the files hold that the people of both games name

## Question

Do the paths in the records of people, races, hairs, eyes, head parts and garments name files when they are counted from `meshes` and `textures`? Which skeleton do people name, which movements lie beside it, how do the parts of a head stand in their files and from what do they hang, and which shapes of a body are there only for a body that is not whole? How do the numbers of the colour of a face add up?

## Hypothesis

The claims C2, C9 to C11, C13 and C16 of the spec, and that a text in a file says from which bone it hangs.

## Tried above

- rung 1: see these claims.

## Inputs

The records of every person of the plugins, with their templates and their lists at the lowest level, and every file that these name, read as data with the readers of this project. Counted were endings, types of blocks, numbers of body parts, the beginnings of the names of shapes, names of bones and of files, and places of nodes. Names of people and texts were not written down. The count of the people is part of the report on the real files (`cargo xtask game-data --table`, section "people"); the look into the single files was done once with a throwaway program.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| people | count | none | How many people there are, and how many have each part of a look |
| models_with | count | models | How many models of a kind have a property |
| place | float | units | Where a node or the middle of a shape is |

## Expected

Every path names a file. Every person names the same skeleton. The two shapes of a hair have the two names.

## Proved wrong by

A path without a file, a second skeleton of people, or a hair with other shapes.

## Result

Supported in most parts. The first number is that of New Vegas and the second that of Fallout 3.

- **People**: 4,220 and 2,719. All of them have a race, and every file that a record names for a skeleton, a body, a hand, a head, eyes, a mouth, hair, clothes or a texture is there and is read. All faces have 50, 30 and 50 numbers, those of the races too.
- **Skeletons**: 4,186 and 2,563 people name `Characters\_Male\Skeleton.NIF`, men and women. The other 34 and 156 name `marker_creature.nif`, which has one node and no bones. All of them have a template.
- **Movements**: `mtidle` lies in `locomotion` beside the skeleton. The walks and runs lie in its folders `male`, `female` and `child`: `mtforward`, `mtbackward`, `mtleft`, `mtright` and the same with `mtfast`. Beside them is a folder `hurt`. The races whose record has the mark for children have the height 0.8.
- **The root of a movement**: at rest the bone `Bip01` is 67.8 units up and has a quarter turn, and `Bip01 NonAccum` below it has neither. In `mtidle` the first has no track and the second is 66.3 units up with that turn. In the walks and the run that were read, the first goes from the origin straight ahead (102 units in 1.2 seconds, 283 in 0.8) and the second is 59 to 66 units up with the turn.
- **Hair**: all 61 and 61 models have two shapes, whose names begin with NoHat and Hat, and beside each lie a file with `nohat` and one with `hat` at the end of its name. Each of these has as many corners as one of the shapes.
- **The corners of hair**: all 142 shapes of hairs, beards and brows of each game have the bit for hair and four numbers at each corner in the place of a colour. The mean of the first goes from 0.06 to 0.78. The second and the third are above 0.98 at every corner of 126 shapes, and the fourth is 1.
- **The shape of a face**: the EGM file beside a head has 1,449 or 2,289 corners for a shape of 1,211, that of an eye 245 for 49, and that of any other part as many as the shape. Beside 49 of 108 and 49 of 64 models that are worn on the head lies one too.
- **Skin**: a model for a hand or a head has one part, and it is marked as skin. Of 22 and 12 models for a body with the texture that a race names for each, 8 and 10 have a second part that is not marked. Its texture is never the one of the race.
- **Shades**: the part 3 of a body is an EGT file in every race and for both sexes. Each game has ready pictures for a face, `_0.dds` in `facemods`, and for a body, `modbodymale.dds` and `modbodyfemale.dds` in `bodymods`: 3,034 and 1,881 for faces under the plain FormID. The mean of a picture is 127 plus 0.49 times the sum of the person plus 0.49 times that of the race, in steps of 255, for red, green and blue. That explains 98 to 99 and 97 to 98 percent of how they differ, for 3,032 and 1,731 people. The pictures for the bodies of the same people give 0.46 to 0.49 for both, which explains 94 to 99 percent. Most races with a dark texture of their own have numbers of the race near 0; one takes up to 48 steps away. Dark races with the texture of the light ones take 26 to 91 steps away.
- **Parts without a skin**: the head has a skin. Hair, eyes, teeth, tongues, mouths, beards, brows and 40 and 39 of the shapes of hats and glasses have none and lie at the root of their file, around its origin and with the top along Z. The skin of every head takes its places to the head bone by one and the same turn, and the node `HeadAnims` of the skeleton, below the head bone, has that turn too. So the places of a head count from the head bone, along the axes of a standing figure. The way from a part to its file is one of two turns, and no other: none, for all hairs, beards, brows, hats and glasses and one set of a mouth, teeth and a tongue, or that of the head bone, for all eyes and the other mouths, teeth and tongues. Without that turn the middle of an eye is 2.2 to 2.6 units to its side, 6.6 to 8.2 to the front and 7.1 to 9.0 up from the head bone.
- **From what they hang**: these models have a text named `Prn` at their root that names `Bip01 Head`: all hairs, eyes, beards and brows, all mouths, teeth and tongues but one of each kind, and 21 of the 40 and all of the 39 models without a skin that are worn on the head. The four models of the computer on the arm name `Bip01 L ForeTwist`, and their places count along the bone.
- **Caps**: of the shapes with a skin on 270 and 144 garments for the body, 1,185 and 585 have only pieces with a number from 100 to 113 or from 200 to 213. In 3 shapes and 1 such pieces are beside others.
- **Garments**: of those that people have, 136 and 77 have the same model for men and women or one model alone, 173 and 125 have two. One has none.
