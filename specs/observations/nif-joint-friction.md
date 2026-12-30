---
id: nif-joint-friction
spec: nif/joints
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

# Observation: what the last number of a joint does

## Question

Does a limb come to rest sooner when the number behind the angles of its joint is larger?

## Hypothesis

Yes.

## Tried above

- rung 1: the description names the field and gives neither a unit nor what it does (spec C6).
- rung 2: [skeleton-joints](skeleton-joints.md) finds 100 at two of three joints and numbers from 0 to 6,000 at the others, and not what they do.

## Inputs

The original with the script extender, the capture plugin of this project and JIP LN. No other mod. A creature of the project, whose skeleton and skin are made by code: a trunk of 40 kilograms that lies on the floor of an empty room, and one arm of 5 kilograms on a hinge with limits from -1.5 to 1.5, level at the start and with its line level too. There are four of them, equal but for the number: 0, 10, 100 and 1,000. For each: kill it with Kill, and read the place of the arm's bone 60 times a second for ten seconds. Run it three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| friction | enum | none | Which of the four |
| angle | float | radians | How far the arm hangs below level, for each reading |

## Expected

The arm swings the shorter the larger the number is, and with 1,000 it stays level.

## Proved wrong by

All four arms swing alike.

## Result

Not run yet.
