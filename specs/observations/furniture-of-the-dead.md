---
id: furniture-of-the-dead
spec: nif/furniture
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

# Observation: what becomes of a chair and of its guest when he dies on it

## Question

How does the body of somebody move who is killed on a chair or in a bed, and when can somebody else have the place?

## Hypothesis

The body falls limp out of the pose in which he sat, the chair does not throw it away, and the place is free as soon as he is dead.

## Tried above

- rung 1: a search on 2026-12-28 found no page that says it. The pages about furniture, `GetSitting` and `GetSleeping` of the two GECK wikis (geckwiki.com and geck.uesp.net) could not be opened from here, so somebody should read them in a browser first.
- rung 2: the files have the marks, the poses and the bodies of the bones, and none of them says what happens at a death.

## Inputs

The original with the script extender, and a plugin of the project: a room with a chair, a bench for two and a bed, two people for each of them with a task there, and one place too few on the chair and in the bed. Kill the one who sits or lies with a script, without a push. Write the place of the hip in every frame of the first two seconds, what `GetSitting` and `GetSleeping` give for him in each second, and when somebody else sits or lies there. Wait for ten minutes. Run each piece three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| hip | float | units | The place of the hip in each frame, seen from the chair |
| sits | int | none | What the two functions give for the dead one |
| free_after | duration | seconds | From the death until somebody else has the place |

## Expected

In the first frames the hip is as high as on the chair, and somebody else has the place within the time in which people look for one.

## Proved wrong by

The hip is as high as that of somebody who stands, or nobody ever sits on the chair again.

## Result

Not run yet.
