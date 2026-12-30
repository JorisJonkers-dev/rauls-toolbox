---
id: skeleton-joints
spec: nif/joints
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas data folder with its add-ons, and the folder of Tale of Two Wastelands made from it and Fallout 3; store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: Tale of Two Wastelands for the second folder
scenario: none
capture: two programs outside the repository that read the skeletons and the animations with nvdata-nif and nvengine-assets and print numbers only
runs: 1
reproduced-by: none
---

# Observation: how the bodies on the bones of a skeleton hold together

## Question

Which of its two bones does a joint name first, from which of them do its angles count and to which side, and how far apart are its two ends when the skeleton is at rest?

## Hypothesis

The first bone is the lower one in the tree. Angles count from the first bone to the second. Both ends are at one place, and the pose of the file is within all limits.

## Tried above

- rung 1: the description of the format has the vectors and the angles of each joint. It does not say which body is which, in which direction an angle grows, nor what the plane of a ragdoll joint is measured against.

## Inputs

Read every file of the archives of the folder whose name has the word for a skeleton, each once by its bytes. For each joint take its two ends to the space of the model at rest, by the places of the bones. Then read every animation of the same folder that moves at least half of the bones with a body, take eight moments of each, turn the ends with their bones, and work out every angle in each way in which the fields can be read. Print means and counts.

The lane over every original file ([how to run it](../../docs/features/game-data-lane.md)) counts the joints, their points, which bone is first and the hinges at rest again, under fixed words.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| skeletons | count | files | Different files with a body on a bone |
| bodies, joints | count | blocks | By their kind |
| trees | count | files | Skeletons whose joints are one tree |
| apart | count | joints | By how far the two points are from each other at rest |
| rest | count | hinges | By whether the angle at rest is in the range, with either sign |
| beyond | float | radians | How far an angle is out of its range, as the mean over all moments of the animations of a skeleton and then over the skeletons, for each reading |

## Expected

One reading is within the limits nearly always, and the others are far out of them.

## Proved wrong by

Two readings that are out of the limits equally often: then the animations do not decide.

## Result

Read on 2026-12-27. New Vegas has 57 different skeletons with bodies on their bones, and Tale of Two Wastelands 54.

| | New Vegas | Tale of Two Wastelands |
| --- | --- | --- |
| Bodies on bones | 1,111 | 1,018 |
| Joints | 1,054 | 964 |
| of them ragdoll joints, hinges with limits, hinges, slides | 621, 428, 3, 2 | 574, 379, 3, 8 |
| Joints that contain another one: giving way, breaking | 70, 1 | 14, 1 |
| The most joints of one skeleton | 41 | 43 |
| The most bodies of one bone, and shapes of one body | 1, 2 | 1, 2 |
| Capsules, boxes, balls, hulls | 1,037, 56, 18, 1 | 957, 41, 20, 1 |
| Points apart at rest: below 0.1, 1 and 5 units, and more | 875, 48, 101, 30 | 852, 29, 58, 25 |

**Who holds whom (C3).** Each of these skeletons is one tree: one joint fewer than bodies, no ring and no body alone. In every joint that was looked at the first body is the one that names the joint, and it is the lower one, such as the calf at a knee.

The lane counted it again on 2026-12-28, over every file with the word in its name and a body on a bone, and found exceptions:

| | New Vegas | Tale of Two Wastelands |
| --- | --- | --- |
| Skeletons with bodies | 85 | 81 |
| One tree, and no tree | 83, 2 | 79, 2 |
| Joints whose first bone hangs on the second one | 1,148 | 1,116 |
| Joints whose second bone hangs on the first one | 3 | 3 |
| Joints of two bones of which neither hangs on the other | 3 | 5 |

The two that are no tree are the same in both: 17 bodies with 12 joints and 16 with 11, each in five groups that no joint holds together. The reader left no joint of them out. None has a ring.

**Hinges (C5).** The angle at rest, from the second body to the first one, or the other way:

| In its range | New Vegas | Tale of Two Wastelands |
| --- | --- | --- |
| both ways | 361 | 319 |
| only from the second to the first | 37 | 31 |
| only from the first to the second | 5 | 5 |
| neither way | 25 | 24 |

In the animations the angle is out of its range by 0.126 rad in the mean from the second to the first, and by 0.216 the other way (Tale of Two Wastelands: 0.137 and 0.234). At the elbows of a person it is 0.001 against 0.9.

**The plane of a ragdoll joint (C4).** Eight readings, over the 29 and 34 skeletons that have planes with uneven angles. The number is how far the angle is out of its range, in radians:

| The angle by which | leans towards | New Vegas | Tale of Two Wastelands |
| --- | --- | --- | --- |
| the line of the first body | the plane direction of the second | 0.065 | 0.070 |
| the same | away from it | 0.152 | 0.137 |
| the same | the third direction of the second, and away from it | 0.106, 0.106 | 0.103, 0.106 |
| the line of the second body | the plane direction of the first | 0.154 | 0.138 |
| the same | away from it | 0.079 | 0.079 |
| the same | the third direction of the first, and away from it | 0.098, 0.098 | 0.102, 0.098 |

The first reading is the best one in both. The one from the second body away from the first is nearly the same angle, as long as a joint is not twisted much, and comes second. At the shoulders of a person it is 0.02 for these two and 0.4 for their opposites, so an arm of a person goes to the front and not to the back.

**The twist (C11).** 13 and 19 skeletons have uneven ones. From the first body to the second it is out of its range by 0.133 and 0.124, and the other way by 0.161 and 0.131. That is no answer.

**The limits are no fence for the animations.** With the best reading a lean is still beyond the cone by 0.17 rad in the mean, and one frame in three is more than 0.1 beyond it. So a fall begins outside of some limits, and whoever moves bodies has to bring them back softly.

**Files without joints.** Counted on 2026-12-28 over every archive of both folders, each different file once, also those that a later archive replaces. So there are more of them than in the first table.

| | New Vegas | Tale of Two Wastelands |
| --- | --- | --- |
| Files with the word for a skeleton in their name | 100 | 83 |
| No body on any bone | 15 | 4 |
| One body, and so no joint | 12 | 9 |
| of them with a weight of 0 kilograms | 8 | 6 |
| Bodies with joints | 73 | 70 |
| of them with a body of 0 kilograms | 0 | 0 |

By claim C8 of [solid-shapes](../nif/solid-shapes.md) nothing can move a body of 0 kilograms. All 14 of them also have the way to move 7, not at all, and the care 1, fixed, of the same claim.

**Hypothesis and result.** The first bone is the lower one, as expected. Angles of hinges count from the second bone and not from the first one, which is the contrary. One joint in eight has its ends more than a unit apart, and one hinge in seventeen is out of its range at rest.
