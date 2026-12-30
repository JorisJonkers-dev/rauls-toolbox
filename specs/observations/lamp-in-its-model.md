---
id: lamp-in-its-model
spec: light/rooms-and-lamps
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-28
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

# Observation: from where a lamp with a model shines

## Question

Does the light of a placed lamp come from the place of its reference, or from the node `AttachLight` of its model? And does it go along when an animation turns that node?

## Hypothesis

From the node, and it goes along. A model without such a node, and a lamp without a model, shine from the place of the reference.

## Tried above

- rung 1: the page of the record (fopdoc, LIGH) says that a lamp can have a model, and nothing of its nodes. The pages of the GECK Wiki in the archive speak of lights that an artist puts into the model of something else.
- rung 2: 16 of the 38 models that lamps have in a Tale of Two Wastelands have such a node, and in 10 of them it is not at the foot. The files do not say what reads it.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender and, for New Vegas, JIP LN and JohnnyGuitar NVSE. A plugin of this project's own with one room: a box of flat grey surfaces, made by code, without a sound, a person or anything else in it. The light around and the directed light of the room are black, and it has no fog. Before one wall stands a white lamp with the radius 512 and the exponent 1, whose reference is on the floor, 100 units from the wall. Its model is one small cube, made by code, in four forms: with a node `AttachLight` 200 units over the foot, with the same node named `AttachLight02`, with it named `Other`, and with `AttachLight` in a node that an animation turns once in eight seconds, 100 units beside the middle. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points on the wall, every 25 units from the floor to 400 units over it. The picture stays private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| model | enum | none | Which of the four forms |
| time | float | seconds | Since the room was entered, for the one that turns |
| height | float | units | Of the point of the wall that is the brightest |
| side | float | units | How far that point is beside the lamp |

## Expected

200 units for the first two, 0 for the third, and for the last a point that goes to and fro by 100 units to each side once in eight seconds.

## Proved wrong by

The same height for the first and the third, or a point that stays where it is for the last.

## Result

Not run yet.
