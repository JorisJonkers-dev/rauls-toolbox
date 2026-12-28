---
topic: joints
system: nif
status: draft
---

# The bodies of bones and their joints

## Scope

What the public description of the format says about the solid bodies on the bones of a skeleton file and about what holds two of them together, in the files of Fallout 3 and New Vegas (container version 20.2.0.7, second user version up to 34), and which reading of it fits the skeletons and the animations of the game. The bodies themselves, their shapes, their filter and the order of the fields of a joint are in [solid-shapes](solid-shapes.md); this page does not repeat them.

Left out are what the game does with a body that falls, the poses for dead bodies (`bhkPoseArray`), and joints of things that are no skeleton. How a body falls in this project is a design of its own: [bodies that fall](../../docs/design/bodies-that-fall.md).

## Sources

Nothing is quoted from them. Names, orders and numbers were taken from the first, and none of its wording.

| Page | Address | Read |
| --- | --- | --- |
| NifTools, the description of the format (GPL-3.0), revision 292bb940 | https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml | 2026-12-27 |

The counts are in the observation [skeleton-joints](../observations/skeleton-joints.md).

## What is read of each kind of block

| Kind of block | What the reader does |
| --- | --- |
| `bhkBlendCollisionObject` with a `bhkRigidBody` or `bhkRigidBodyT` | Read: one body for its bone |
| The shapes of such a body | Read as [solid-shapes](solid-shapes.md) says |
| `bhkRagdollConstraint`, `bhkLimitedHingeConstraint`, `bhkHingeConstraint`, `bhkBallAndSocketConstraint` | Read, with how far they turn |
| `bhkPrismaticConstraint`, `bhkStiffSpringConstraint` | Read as a joint that turns every way about its point (C8) |
| `bhkMalleableConstraint`, `bhkBreakableConstraint` | The joint in it is read |
| `bhkBlendController` | Left out: a movement (C9) |
| `bhkOrientHingedBodyAction`, `bhkBallSocketConstraintChain` and every other kind that a body names | Left out |
| A joint that is damaged, whose angles are in the wrong order, or that names a body which is not read | Left out by name; the bodies are there without it |
| A body with a number that is none | Refused, with the number of the block |

## The body of a bone

### C1

- claim: A bone names a `bhkBlendCollisionObject`, which has the fields of the usual joining block and then two numbers of 32 bits, and two more of them in files below the second user version 9.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-27
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C2

- claim: Besides its weight a body says what share of its speed and of its turning speed it loses in a second, how hard it slides over something, and how much of its speed it keeps when it bumps into something.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-27
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A body of the game that has a number below 0 in one of these fields.

## Who holds whom

### C3

- claim: The first body of a joint is the lower one in the tree of the bones in more than 99 of 100 joints, and it is the body that names the joint. The second one is the bone that it hangs on. The bodies of a skeleton and their joints are one tree, one joint fewer than bodies, but in two files of each game, whose bodies are five groups that no joint holds together. No skeleton has a ring.
- tag: observed
- source: observation:skeleton-joints
- method: counted in the owner's data files, read as data; the numbers are in the observation
- tried: rung 1: the description has two bodies in a row and no word on which one is which. Rung 2: observation:skeleton-joints
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skeleton of the game with a ring of joints, or more than one joint in a hundred whose first body is not the lower one.

## How far a joint turns

### C4

- claim: A ragdoll joint lets the lines of its two bodies lean from each other by at most the angle of its cone. The angles of its plane say how far the line of the first body may lean towards the second body's direction for the plane, and below 0 away from it.
- tag: observed
- source: observation:skeleton-joints
- method: counted in the owner's data files, read as data; the numbers are in the observation
- tried: rung 1: the description has the vectors and the angles and no word on which body is measured against which. Rung 2: observation:skeleton-joints tries all eight ways to read the plane, and this one is the least out of the limits in the animations of both installs
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An animation of the game in which most arms are further out of the plane with this reading than with another one.

### C5

- claim: A hinge turns about its line. Its angle is the one from the zero direction of the second body to that of the first one, and it grows by the right-hand rule about the line.
- tag: observed
- source: observation:skeleton-joints
- method: counted in the owner's data files, read as data; the numbers are in the observation
- tried: rung 1: the description has the vectors and the two angles, and no direction. Rung 2: observation:skeleton-joints finds 37 hinges whose angle at rest is in range only in this direction and 5 only in the other one, and in the animations this direction is the less wrong one
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A knee of a person in the game that bends to the front.

### C11

- claim: The angle of the twist is the one from the first body's direction for the plane to that of the second one, about the line between both lines when each is brought there the shortest way. It grows by the right-hand rule.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has two angles and no direction. Rung 2: observation:skeleton-joints finds this direction a little less out of the limits than the other one, which does not decide it: most joints have the same angle to both sides. Request: nif-joint-twist
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A joint with an uneven twist that a limp body of the game turns further to the other side.

## How hard a joint is, and what else holds

### C6

- claim: The last number of a hinge with limits and of a ragdoll joint that is no angle says how hard the joint turns by itself: the larger, the harder.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has the field and no unit. Rung 2: observation:skeleton-joints finds 100 at two of three joints, and does not say what it does. The reader passes it on and nothing uses it. Request: nif-joint-friction
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two bodies of the game that differ in nothing but this number fall the same way.

### C7

- claim: A ragdoll joint has for each body its line, the direction that its plane is measured from, a third one across both, and the point; then the widest lean, the lowest and highest angle of the plane, those of the twist, and how hard it turns. In files up to the second user version 16 the vectors of each body are the point, the direction of the plane and the line. A hinge with limits has in that older order the point, the line and both directions across it for the first body, and the point, the line and the second direction across it for the second one.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-27
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of the older order whose lines lie along no limb when it is read like this.

### C8

- claim: A slide lets its bodies only move along a line, and a spring keeps their points at a distance. The reader takes both as a joint that turns every way about its point.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has the fields. Rung 2: observation:skeleton-joints finds two slides in New Vegas and eight with Tale of Two Wastelands, all in devices, and no spring in a skeleton
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A device of the game that visibly slides apart when it breaks down.

### C9

- claim: `bhkBlendController` at a bone says that the animation moves the body along while its owner lives. Nothing in it is needed for a fall.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has the block without a word on what it does. Rung 2: observation:skeleton-joints finds one at most bones. The reader names it and goes on
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A skeleton whose bones fall another way in the game when the block is taken out.

### C10

- claim: In the pose of the file the two points of a joint are less than a tenth of a unit apart at four of five joints, and more than 5 units at one of thirty-five. The two lines of a hinge are the same up to a fiftieth at three of four.
- tag: observed
- source: observation:skeleton-joints
- method: counted in the owner's data files, read as data; the numbers are in the observation
- tried: rung 1: the description says nothing on it. Rung 2: observation:skeleton-joints
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skeleton of a person in the game whose points lie apart.

## Open questions

- What a joint does whose points or lines are apart at rest (C10). In this project the pose of the file wins, because every animation begins there.
- What the number of C6 means and in which unit it is.
- How hard the original pushes whoever dies. No block here says it, but it decides what the joints have to hold. Request: [push-of-a-death](../observations/push-of-a-death.md).
- What the original does with a creature whose skeleton has no bodies.
- What `bhkPoseArray` does: it has poses for dead bodies, and nothing reads it yet.
