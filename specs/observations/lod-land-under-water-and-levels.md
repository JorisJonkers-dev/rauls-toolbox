---
id: lod-land-under-water-and-levels
spec: none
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

# Observation: whether far land shows through far water and beside a coarser level

## Question

1. Can the far land below a far water plane be seen through the water, and down to which depth?
2. Are the far blocks of two levels ever drawn over the same ground at the same time, also for a few frames while the player
   moves?

## Hypothesis

1. Far water covers what is under it from any depth.
2. A block of a level goes in the frame in which the four finer blocks come.

## Tried above

- rung 1: no saved page says how the far water is drawn or how the levels change.
- rung 2: the blocks in the data files hold a water plane and the land under it. The data does not say what is seen.

## Inputs

A made-up world 64 cells wide, with far blocks made by `raul lod generate`. In the first run the ground under a lake has steps
at 64, 128, 256, 512, 1,024 and 4,096 units below the water, each in a colour of its own. In the second run each level has a
colour of its own and stands 200 units above the finer one. Look at the lake from three cells and from ten cells away, at noon
and at night. Then walk 20 cells in a straight line and record every frame.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| deepest_seen | int | world units | The deepest step whose colour can be told through the water, 0 for none |
| frames_with_two_levels | int | frames | Frames in which two colours are seen over the same ground |

## Expected

0 and 0.

## Proved wrong by

Any step whose colour is seen through the water, or any frame with two levels at the same place.

## Use

With 0 for the first, land deeper than the margin under the water can join `terrain.drop_unseen` without a number that the
owner has to guess. With 0 for the second, nothing of a level lies under another and there is nothing to leave out.
