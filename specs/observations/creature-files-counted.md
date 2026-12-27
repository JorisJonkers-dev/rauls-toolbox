---
id: creature-files-counted
spec: actors/looks-of-a-creature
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

# Observation: what the files hold that the creatures of both games name

## Question

Do the names in the list of a creature name files in the folder of its skeleton? Which movements lie there, and in which of two places? Has every creature that a plugin put somewhere a body? How often does a record repeat the size and the model of its template?

## Hypothesis

The claims C2, C4 and C5 of the spec.

## Tried above

- rung 1: see these claims.

## Inputs

The records of every creature and of every levelled list of creatures, with their templates, the references to them, the names of all files in the archives and in the folder, and every skeleton and model that a creature names, read as data. Counted were numbers, marks, names of files and of nodes, and whether every bone of a model is in its skeleton. Names of creatures and texts were not written down. The count of the creatures is part of the report on the real files (`cargo xtask game-data --table`, section "creatures"); the rest was done once with throwaway programs.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| creatures | count | none | How many creatures there are, and how many have each part of a look |
| folders | count | none | How many folders of skeletons have a movement, and where |
| references | count | none | How many creatures a plugin put somewhere |

## Expected

Every name is a file beside the skeleton. No movement is in both places. Every placed creature has a body.

## Proved wrong by

A name without a file there, a movement in both places, or a placed creature without a body.

## Result

Supported in most parts. The first number is that of New Vegas and the second that of Fallout 3.

- **Creatures**: 2,235 and 894. Of these 2,175 and 868 have a skeleton, their own or that of a template. The others name none, or a marker without bones, and have no template that gives one. None of them stands anywhere.
- **Whole ones**: 2,107 and 864 have every model, every bone and a movement to stand. In New Vegas 67 name a model that no archive has and 1 names none. In Fallout 3 4 have no movement to stand, and 1 of these names no model. The rest are those without a skeleton.
- **Placed creatures**: 3,739 and 4,398 references. Every one comes to a body, through a template or a list where needed. They are of 42 and 36 skeletons.
- **Names in the lists**: 3,372 of 3,454 and all 1,263 name a file in the folder of the skeleton. The other 82 names of New Vegas are in no archive. They are parts of one add-on of Fallout 3, or stand beside a whole body: 136 placed creatures come, or can come from a list, from records with such a name, and each of these records has other models that are there.
- **Bones**: every model with a skin finds all its bones in its skeleton.
- **Parts without a skin**: of the 274 and 172 models, 85 and 54 have shapes and no skin. 78 and 48 of them have a text named `Prn` at their root that names a bone of the skeleton, and so do the other 7 and 6, whose root is a `BSFadeNode`. These are guns, packs, domes and saws of robots. 10 and 2 models have no shape at all: 8 are smoke and sprays, and 2 of each game have nothing but the node of a gun.
- **Shapes that move the view behind them** (`BSShaderPPLightingProperty` with one of the two flags of refraction, in all models of the archives): 92 and 77 in 83 and 69 models. All are effects, and their first texture is plain white, a dot of light, or one of directions. 3 of each game belong to the jets of one flying robot.
- **Textures**: 25 of the 274 models of New Vegas name a texture that no archive has. These are creatures of Fallout 3 that stand nowhere in New Vegas, but for one robot in 4 places that lacks a mask. In Fallout 3 every texture is there.
- **To stand**: `mtidle.kf` lies beside the skeleton in 48 of 51 and 34 of 37 folders. One more is the folder of people, and the others belong to a marker and to creatures that do not move.
- **To walk and run**: `mtforward.kf` lies beside the skeleton in 7 and 7 folders and in `locomotion` in 29 and 20, `mtfastforward.kf` in 9 and 8 and in 25 and 18. No name is in both places of one folder. None has a run to the side. 1,898 and 649 creatures have a movement to walk or to run ahead.
- **Sizes**: from 0.1 to 4 and from 0.15 to 1.5. Most records of both games have 1.
- **Records and their templates**: of the creatures whose template is a creature of the first plugin, 363 of 386 and all 269 with the mark for the numbers of the fight repeat its size, and 190 of 320 and 37 of 42 without it. With the mark for the model 387 of 413 and 192 of 221 repeat the skeleton and the models, and without it 116 of 293 and 6 of 90.
- **Tale of Two Wastelands** (New Vegas with the output of its package over it, 18 plugins, counted once): 2,770 of 2,844 creatures are whole. 69 have no skeleton. Of 5 others 4 have no movement to stand, one names no model, and one names a model that no archive has. Every model finds its bones. In the pictures of its 66 kinds no texture is missing.
