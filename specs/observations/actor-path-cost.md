---
id: actor-path-cost
spec: world/ground-for-paths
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

# Observation: what a way costs

## Question

Which way does a person take between a short one and a longer one over preferred ground, how much longer may the preferred one be, what does water cost, and how close to a corner does he turn?

## Hypothesis

The length counts, preferred ground counts for less than its length, water for more. The person walks straight between corners and keeps about the radius of his body away from them.

## Tried above

- rung 1: the page on making a mesh says that preferred triangles are used more and gives no number.

## Inputs

The original game with xNVSE and a plugin that gives the list of places of a way, and a test cell of flat ground with a wall between two rooms and two openings, so that the way over the second opening is 1.1, 1.25, 1.5, 2, 3 and 5 times as long as the other. For each length: both openings plain; the longer one preferred; the shorter one in water, for a person and for a creature that does not swim. Note the opening taken and the list of places. In a last run a corner of a wall, with a person and with a creature four times as wide.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| ratio | float | none | Length of the longer way over that of the shorter one |
| case | enum | none | Plain, preferred or water |
| took_longer | bool | none | Whether the longer way was taken |
| points | count | none | Number of places in the list |
| corner_distance | float | units | Smallest distance to the corner |
| body_radius | float | units | Radius of the body in the base record or the mesh |

## Expected

Plain: never the longer way. Preferred: the longer way up to a fixed ratio. Water: the person takes the longer way up to a ratio, and the creature that does not swim always takes it. The wider body turns farther from the corner, by about the difference of the two radii.

## Proved wrong by

A list of places that are the middles of the triangles, or a place clearly nearer to the corner than the radius of the body.

## Result

Not run yet.
