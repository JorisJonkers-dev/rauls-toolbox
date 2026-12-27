---
id: water-wave-size
spec: records/water
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: how long the waves on water are, and how fast they go

## Question

After how many units does the picture of one layer of waves repeat, how far does it go in a second and to where, and how much does the water mirror when one looks straight down?

## Hypothesis

A picture is as long as the texture coordinate scale of the normals says, in units, times that of its layer in percent, where 0 stands for all of it. In a second it goes by its speed times that length, to where its direction says, from north over east. Straight down the water mirrors the Fresnel amount, times the reflectivity.

## Tried above

- rung 1: the pages name the numbers and what they change, and give no unit. One of them warns that what it says of the scale may be wrong.
- rung 2: [water-of-the-files](water-of-the-files.md) has the range of each number. They fit water in a light wind when they are read as above, and that is no proof.

## Inputs

The original game with a small plugin made for the test: an empty outside cell with level water, a row of posts 100 units apart in it, and a kind of water of its own. Its picture of waves is made for the test too: flat, with one bump. The first two layers have the strength 0, the third 1.

First, from straight above at 2,000 units, with a texture coordinate scale of 1,000 and then of 450, and with 100, 50 and 0 percent for the layer, note the distance between two bumps by the posts. Then, with a speed of 0.1 and a direction of 0 and of 90, note how far a bump goes in 10 seconds, and to where. Last, without waves, under a sky of one colour, look straight down and then at 45 and at 10 degrees above the water, with a Fresnel amount of 0.02 and of 0.75, a reflectivity of 1 and a deep colour of black, and note how bright the water is against the sky.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| scale | float | none | Texture coordinate scale of the normals |
| percent | float | percent | That of the layer |
| repeats_after | float | units | Distance between two bumps |
| way | float | units | How far a bump goes in 10 seconds |
| heading | float | degrees | To where it goes, from north over east |
| fresnel | float | none | Fresnel amount |
| angle | float | degrees | Angle between the look and the water |
| mirrored | float | none | How bright the water is, as a part of the sky |

## Expected

1,000 and 450 units at 100 percent, half of them at 50, and at 0 the same as at 100. A way of the speed times 10 times that distance. A part of 0.02 and of 0.75 straight down, and nearly all of the sky at 10 degrees in the second case.

## Proved wrong by

Bumps that are the same distance apart with both scales, or no bumps at all with 0 percent.

## Result

Not run yet.
