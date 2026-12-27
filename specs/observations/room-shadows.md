---
id: room-shadows
spec: light/rooms-and-lamps
rung: 3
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

# Observation: whether the directed light of a room throws a shadow, and from where it comes

## Question

Does the directed light of a room throw a shadow, and which direction do its two numbers give?

## Hypothesis

It throws none. The two numbers are degrees and say where the light goes: one turns it around the vertical axis and the other one lifts where it goes to. In the files of both games 270 is the most frequent number for Z (observation lights-of-rooms), and it would be a light from straight above.

## Tried above

- rung 1: the pages name the two numbers and give no unit, and none speaks of shadows inside.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender and, for New Vegas, JIP LN and JohnnyGuitar NVSE. A plugin of this project's own with one room: a box of flat grey surfaces, made by code, without a sound, a person or anything else in it. The light around is black, the directed light white, and there is no lamp. In the middle stands a pillar, and in front of each wall a white ball of 64 faces, so that the brightest face shows from where the light comes. Read the brightness of the floor on all four sides of the pillar and the brightest face of each ball for the pairs 0 and 0, 90 and 0, 0 and 45, 90 and 45, and 0 and 270 of XY and Z. SetInteriorLightingTraitNumeric sets them in New Vegas; for Fallout 3 the plugin has five rooms. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of the surface. The picture stays private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| rotation_xy | int | none | The first number |
| rotation_z | int | none | The second number |
| floor_least | float | share of white | The darkest of the four sides of the pillar |
| floor_most | float | share of white | The brightest of them |
| light_from_heading | float | degrees | The direction from which the light comes, clockwise from north |
| light_from_height | float | degrees | How high it comes from |
| has_a_shadow | bool | none | Whether an edge of a shadow is seen on the floor |

## Expected

The floor has the same brightness on all sides of the pillar. One of the two numbers turns the light by 90 degrees, and the other one lifts where it goes to by 45. With 0 and 270 the floor is the brightest surface.

## Proved wrong by

An edge of a shadow on the floor, a light that turns by another angle, or a floor that is black with 270 for Z.

## Result

Not run yet.
