---
id: particle-files
spec: nif/particles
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

# Observation: whether the particles in the model files are as the public description has them

## Question

Which kinds of systems, modifiers and controllers do the models of the two games have, does every block end where the description says, and do the numbers in them fit the guesses of the spec on pictures (C8), order (C11), angles (C31), lists of systems (C7), hidden things (C40) and rows of pictures (C42)?

## Hypothesis

Every block ends there. The rest is as those claims say.

## Tried above

- rung 1: the description of the format has every field and most of the usual numbers. It does not say in which order the four numbers of a picture come (C8), which end of the order is first (C11), in what the two angles of an emitter are measured (C31), whether a system in a list is a child too (C7), what a controller does to the flag that hides a thing (C40), and which texture of a shader a row of pictures changes (C42).

## Inputs

Run `cargo xtask game-data` on a machine that has the games, as [the page of the lane](../../docs/features/game-data-lane.md) says, and take the report on every original file. It reads each model with `nvdata_nif::particles` and prints counts under fixed words: no name of a file, of a thing in it or of a texture, and none of its bytes.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| a system of particles, by its type | count | systems | How many of each of the three |
| a modifier, a controller of particles, by its type | count | blocks | How many of each |
| what is left out, by its type and the reason | count | blocks | Blocks that end too early or too late, with a number that is none or without a meaning, or of a type that no reader knows |
| the pictures of a system | count | systems | Systems with one picture or none, and those with several: all four numbers from 0 to 1, or one outside of that. Of those inside, whether the first and the third, or the first and the second, never go beyond 1 when they are added |
| the order of a system | count | systems | Systems whose modifiers are in the list from the lowest number to the highest, or not |
| the angles of an emitter | count | emitters | Emitters whose declination and planar angle with their variations stay within one turn in radians, or go beyond it |
| a list of systems | count | systems | Systems in the list of a `BSMasterParticleSystem` that are a child of a node, or are not |
| a hidden thing | count | things | Hidden nodes, shapes and systems that a `NiVisController` shows, and all others |
| a row of pictures | count | controllers | Rows on a shader by their slot |

## Expected

Nothing is damaged. All four numbers of a picture are from 0 to 1. The numbers of the order rise in nearly every list. No angle goes beyond one turn. The other rows are only counted: nothing public says what they should be.

## Proved wrong by

A block that is named as damaged in more than a few files, a picture far outside of its texture, angles of 90 or 180, or a row of pictures in a slot that a shader does not have.

## Result

Not run yet.
