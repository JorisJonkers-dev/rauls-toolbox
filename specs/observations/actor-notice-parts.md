---
id: actor-notice-parts
spec: actors/noticing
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

# Observation: what the detection value is made of

## Question

How does the detection value depend on distance, line of sight, angle of view, light, movement, the Sneak skill, crouching, Perception, clothes, sleep and the sound of a weapon?

## Hypothesis

It is a sum of a base, a part for sight and a part for sound, both falling with the distance, plus the Perception of the one and less the Sneak skill of the other while he crouches. Beyond a greatest distance nobody is noticed.

## Tried above

- rung 1: the manual lists what counts, and the page Settings names a dozen settings that fit. No page gives a formula or a value.

## Inputs

The original game with xNVSE and a plugin that gives the detection value and the light on a person. One person made for the test, who cannot move or fight, in an empty interior with even light, and the player. Start from: 1,000 units in front, light 50, standing still upright, Sneak 50, Perception 5, no clothes, no weapon. Change one thing at a time and read the value 20 times each: distance from 100 to 8,000 in ten steps; behind a wall, a closed door, glass, a bush, and a low wall that leaves the head free; angle from 0 to 180 degrees in steps of 15; light 0, 25, 50, 75, 100; standing, sneaking, walking and running; Sneak 0 to 100 in steps of 25, upright and crouched; Perception 1, 5, 10; clothes of 0, 10 and 40; asleep; one shot of each sound level, at 500, 1,000 and 4,000 units. Then two things at once: light with distance, crouching with running, and Sneak with distance, at three values each. Then the settings one at a time at double their value, with the value of each setting read first. The distances again in an exterior.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| changed | enum | none | Which thing was changed, or which two |
| setting_name | enum | none | Setting that was changed, or none |
| setting_value | float | as stored | Its value as the game comes |
| distance | float | units | Distance between the two |
| angle | float | degrees | Angle from the front of the person |
| light | float | none | Light on the player, 0 to 100 |
| between | enum | none | Nothing, wall, closed door, glass, bush or low wall |
| line_of_sight | bool | none | What the function for the line of sight gives |
| value_mean | float | none | Mean of the 20 values |
| value_spread | float | none | Highest less lowest of the 20 values |
| noticed | bool | none | Whether the player counts as noticed |

## Expected

The value falls with the distance. Behind a wall a player who stands still has a value below 0, and one who runs a higher one. Glass and a bush count like nothing, a closed door like a wall, and a free head is enough to be seen.

## Proved wrong by

A Sneak skill that changes the value of a player who stands upright, or changes that do not add up when two are made at once.

## Result

Not run yet.
