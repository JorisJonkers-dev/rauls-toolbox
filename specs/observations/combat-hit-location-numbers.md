---
id: combat-hit-location-numbers
spec: combat/hit-damage
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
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

# Observation: which number stands for which part of the body

## Question

Which number does a hit on each part of the body report?

## Hypothesis

0 torso, 1 and 2 head, 3 and 4 left arm, 5 and 6 right arm, 7 to 9 left leg, 10 to 12 right leg, 13 brain, 14 weapon.

## Tried above

- rung 1: the page of FakeHit and the page of DismemberLimb give two lists that do not fit together, and the example on the first page contradicts its own list.

## Inputs

The original game with xNVSE, JIP LN and the 1111 plugin, a new game, normal difficulty, all perks removed. One person who stands still, holding a rifle, with a health of 10000; bring the limbs back to full after every shot. Shoot from a few steps away, twice each at the torso, the head, the upper and the lower arm on both sides, the thigh, the shin and the foot on both sides, and the rifle. Left and right are those of the target. Read GetHitLocation in the event before the damage, and which limb condition goes down.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| aimed_at | enum | none | The part that was aimed at, 1 to 13 in the order of the steps |
| location | int | none | What GetHitLocation returns |
| condition_changed | enum | none | Number of the actor value of the limb that lost condition, -1 for none |

## Expected

The numbers of the hypothesis.

## Proved wrong by

A hit on a leg that reports 4 or 5.

## Result

Not run yet.
