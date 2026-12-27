---
topic: skins-and-animations
system: nif
status: draft
---

# Skins, skeletons and animations in mesh and animation files

## Scope

What the public descriptions of the format say about everything that moves in the files of Fallout 3 and New Vegas (container version 20.2.0.7, second user version up to 34): the tree of nodes, the skin of a shape with its bones, weights, partitions and body parts, and the animations of a file with their targets, keys, splines and text keys. The container and the still shapes are with the crate `nvdata-nif` ([README](../../crates/nvdata-nif/README.md)). Which animation an actor plays, how animations mix, collisions, particles and the notes of a sequence are left out.

The sources are about the files. What the game does with them is a hypothesis wherever no page says it, and each of those has an observation request.

## Sources

Nothing is quoted from them. The first is a data file with the fields of each block; names, orders, sizes and numbers were taken from it, and none of its wording.

| Page | Address | Read |
| --- | --- | --- |
| NifTools, the description of the format (GPL-3.0), revision 292bb940 | https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml | 2026-12-25 |
| PyFFI, the pages of NiGeometry and NiBSplineData | https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiGeometry-class.html and https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiBSplineData-class.html | 2026-12-25 |
| MWSE, niSkinData, the kinds of keys and the orders of angles. About Morrowind, whose engine library is an earlier version. | https://mwse.github.io/MWSE/types/niSkinData/, https://mwse.github.io/MWSE/references/ni/animation-key-types/ and https://mwse.github.io/MWSE/references/ni/euler-rotation-key-orders/ | 2026-12-25 |
| Splines, the curves of Kochanek and Bartels at even and at uneven times | https://splines.readthedocs.io/en/latest/euclidean/kochanek-bartels-uniform.html and https://splines.readthedocs.io/en/latest/euclidean/kochanek-bartels-non-uniform.html | 2026-12-25 |

## Nodes

### C1

- claim: A node lists the blocks below it by their numbers. Each node may have a name, and an animation file finds the node that it moves by that name, not by a number.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An animation file of the game that names a node by the number of its block.

## Skins

### C2

- claim: A shape names a skin block, `NiSkinInstance`. That block has, in this order: a link to the skin's data, a link to its partitions or none, a link to the node that is the root of the skeleton, the number of bones as 32 bits, and a link to a node for each bone.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skin block of the game whose size is not 16 bytes and 4 for each bone.

### C3

- claim: The data of a skin, `NiSkinData`, has: a transform (nine numbers of a rotation, three of a move, one scale), the number of bones as 32 bits, one byte that says whether weights follow, and for each bone a transform, a sphere (centre and radius), the number of weights as 16 bits and, when the byte is set, that many pairs of a vertex number of 16 bits and a weight of 32 bits.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C4

- claim: The bones in the data are those of the skin block, in the same order.
- tag: documented
- source: https://mwse.github.io/MWSE/types/niSkinData/
- method: read, 2026-12-25; the page is about the engine library of an earlier game
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skin of the game whose data has another number of bones than its skin block.

### C5

- claim: A tool that binds a shape to a skeleton stores this. The transform of a bone takes a point from the space of the shape to the space of that bone, as both stood when they were bound. The transform of the whole skin takes a point from the space of the skeleton's root to that of the shape.
- tag: documented
- source: https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiGeometry-class.html
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skin of the game in which a bone's transform is not close to the way from the shape to that bone in the pose in which it was bound.

### C6

- claim: The game puts a vertex where its bones put it: for each bone the vertex goes through that bone's transform of the skin and then through the place where the bone is now; the results are added, each times its weight. The place of the shape in the tree and the transform of the whole skin do not change where the vertex is in the world.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the pages say what a tool stores, not what the game does with it. Request: nif-skin-vertex-place
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A skinned shape that moves in the game when only the node above the shape moves, and none of its bones.

### C7

- claim: The partitions of a skin, `NiSkinPartition`, are pieces of the shape that each need few bones. The block has their number as 32 bits, and for each: the numbers of vertices, triangles, bones, strips and weights per vertex, 16 bits each; the bones; a byte and, when it is set, a vertex map; a byte and, when it is set, the weights, vertex by vertex; the length of each strip; a byte and, when it is set, the strips, or the triangles when there is no strip; a byte and, when it is set, one byte for each weight that says to which bone it belongs. Later games have more fields.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C8

- claim: In a partition, a bone is a place in the list of bones of the skin, the byte of a weight is a place in the list of bones of the partition, and the vertex map gives for each vertex of the partition its number in the shape.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A partition of the game with a bone number at or above the number of bones of its skin.

### C9

- claim: The triangles and the strips of a partition count the vertices of the partition, not those of the shape.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: PyFFI has one function for the triangles and one for the triangles mapped to the vertices of the shape, which fits, but no page says it in words. Request: nif-skin-partition-numbers
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A partition of the game with a corner at or above its own number of vertices.

### C10

- claim: A vertex of a partition has four weights as a rule, also when fewer bones move it.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A partition of the game with another number of weights per vertex.

### C11

- claim: `BSDismemberSkinInstance` is a skin block with a list at its end: a 32-bit number, and for each entry 16 bits of flags and the 16-bit number of a body part. Bit 0 of the flags is about showing the piece in the editor. Bit 8 says that a new set of bones begins with this piece.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C12

- claim: Entry number n of that list is the body part of partition number n.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the pages describe both lists and do not say how they belong together. Request: nif-skin-partition-numbers
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shape of the game with as many entries as partitions, in which the partition of an arm has the entry of a leg.

### C13

- claim: The numbers of the body parts of Fallout 3 and New Vegas are: 0 torso, 1 and 2 head, 3 and 4 left arm, 5 and 6 right arm, 7 to 9 left leg, 10 to 12 right leg, 13 brain. With 100 added it is the cap that closes that part where it came off, with 200 added the cap of the torso there, and 1000 times the number is the section of the torso next to it.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A body mesh of the game with a number outside these.

## Sequences

### C14

- claim: The root of an animation file is a `NiControllerSequence`, one animation. A model has its own in a list of a `NiControllerManager`.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An animation file of the game without such a root.

### C15

- claim: A sequence has: its name, the number of its targets as 32 bits, one more 32-bit number about how that list grows, the targets, a weight, a link to its text keys, the kind of repeat as 32 bits, a frequency, a start and a stop time, a link to the manager and the name of the accumulation root, which is the node that takes the movement that adds up. Then come links to notes: none when the second user version is below 24, one link from 24 to 28, and above that a 16-bit number and that many links.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C16

- claim: A target has a link to an interpolator, a link to a controller, one byte of priority, and five names: of the node, of the type of a property, of the type of the controller, of the controller and of the interpolator. Names are numbers in the string table of the file, or -1. The byte is there in files of these games only. It is low for standing about and high for the parts of an animation that matter.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target in an animation of the game that takes another number of bytes than 29.

### C17

- claim: The kind of repeat is 0 for from the beginning again, 1 for back and forth, and 2 for staying at the end.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence of the game with the number 0 that plays once.

### C18

- claim: Text keys, `NiTextKeyExtraData`, are a name, a 32-bit number and that many pairs of a time and a text. They mark where parts of the animation begin and end, and set off sounds.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text key of the game with more fields than these.

## Tracks

### C19

- claim: What moves a target is its interpolator. `NiTransformInterpolator` has a move, a turn and a scale and a link to keys, `NiTransformData`; `BSRotAccumTransfInterpolator` has the same fields. `NiFloatInterpolator`, `NiPoint3Interpolator`, `NiColorInterpolator` and `NiBoolInterpolator` have one value and a link to its keys, in `NiFloatData`, `NiPosData`, `NiColorData` and `NiBoolData`. `NiBoolTimelineInterpolator` has the fields of `NiBoolInterpolator`. The value counts where there are no keys.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An interpolator of the game with keys and a value where the value is what one sees.

### C20

- claim: A value that nobody set is the lowest number that 32 bits of a float can hold, about -3.4 times 10 to the power 38, and 2 for a truth value.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target in the game that goes to that place.

### C21

- claim: Where an interpolator has neither keys nor a value for the move, the turn or the scale, the node keeps its own.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the pages give the number of a value that is not set and not what happens with it. Request: nif-track-without-value
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A node that goes to zero under an animation that sets only its turn.

### C22

- claim: A group of keys is a 32-bit number and, when it is not 0, the kind of the keys as 32 bits and the keys: a time and a value. Keys of kind 2 have two tangents more, called forward and backward, in this order, of the type of the value; only those of a turn do not (C24). Those of kind 3 have tension, bias and continuity more, in this order.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group of keys in the game's files that these fields do not use up exactly.

### C23

- claim: The kinds are: 1 straight from key to key, 2 with tangents, 3 with tension, bias and continuity, 4 three groups of angles (for turns only), 5 each value stays until the next key.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group of keys in the game's files with another number.

### C24

- claim: `NiTransformData` has the keys of the turn, then a group for the move and one for the scale. The keys of the turn are a 32-bit number and, when it is not 0, the kind, and then for each key a time, four numbers (the real one first) and, for kind 3, the three numbers. They never have tangents. For kind 4 the number is 1 and three groups of numbers follow instead, one for each axis.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C25

- claim: Before the first key a track has the value of the first, and after the last key that of the last. When two keys have one time, the second one counts from there on.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page says what happens outside the keys. Request: nif-track-without-value
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A node that goes on moving in its old direction after the last key of a sequence that lasts longer.

### C26

- claim: Kind 2 is a curve of Hermite: from key to key a polynomial of the third degree that has the values and the tangents of both keys.
- tag: documented
- source: https://mwse.github.io/MWSE/references/ni/animation-key-types/
- method: read, 2026-12-25; the page is about the engine library of an earlier game, and the curve is the usual one of that name
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence with such keys whose middle, measured in the game, is not on that curve.

### C27

- claim: In the piece between two keys, the tangent that counts is the forward one of the first key and the backward one of the second. A tangent is a change over the whole piece, not over a second.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the names of the two suggest which is which; no page gives their unit. Request: nif-key-tangents
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Keys whose tangents agree with the slope of the curve only when they are multiplied by the length of the piece, or when the two are exchanged.

### C28

- claim: Tension, bias and continuity make the tangents from the values of the keys before and after, by the formulas of Kochanek and Bartels: with all three at 0 the tangent is half of the way from the key before to the key after. Their paper has a correction for keys at uneven times.
- tag: documented
- source: https://splines.readthedocs.io/en/latest/euclidean/kochanek-bartels-uniform.html
- method: read, 2026-12-25; that the engine means these formulas follows from the names of the three numbers
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sequence with such keys whose middle, measured in the game, is not on that curve.

### C29

- claim: The correction for uneven times makes the speed the same before and after a key: the tangent of a piece is multiplied by twice its length and divided by the length of both pieces at the key. At the first and at the last key, the piece that is missing counts as one like its neighbour.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the pages on the curve say that a correction is meant and leave the ends open; nothing says what this engine does. Request: nif-key-curve-ends
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A sequence with keys at 0, 1 and 3 seconds that passes its middle key with a jump in speed.

### C30

- claim: Turns of kind 1 go the shorter way from key to key, at an even speed. Turns of kind 2, which have no tangents in the file, do the same. For kind 3 the four numbers run on the curve of that kind, each key with the sign that is nearer to its neighbour, and the result is brought to length 1.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: no page says how a turn runs between two keys. Request: nif-turn-between-keys
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A sequence with two such keys a quarter turn apart, whose middle is not an eighth of a turn.

### C31

- claim: The three groups of kind 4 are angles in radians about the axes X, Y and Z. The turn about X comes first, then the one about Y, then the one about Z, each about an axis that stands still.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: a page on the engine library of an earlier game lists nine orders with X, Y, Z as number 0, and the file has no field for an order. Request: nif-angle-order
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A test animation with a quarter turn about X and one about Z that leaves the node in the pose of the other order.

### C32

- claim: The four numbers of a turn w, x, y, z turn a vector counter-clockwise about (x, y, z), seen from its tip, as the nine numbers of a node do when each coordinate is a row times the vector.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the pages name the four numbers and do not say how they belong to the nine. Request: nif-angle-order
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A node of the game whose turn in a skeleton and whose first key in an animation that starts from that pose are each other's opposite.

## Compressed splines

### C33

- claim: `NiBSplineTransformInterpolator` has a start and a stop time, a link to the numbers (`NiBSplineData`), a link to how many points a curve has (`NiBSplineBasisData`), the three values of a pose, and for the move, the turn and the scale a 32-bit handle. A handle of 65,535 means no curve. `NiBSplineCompTransformInterpolator` has six numbers more, an offset and half a range for each of the three. There are such blocks for one number and for three numbers too, with one handle.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of these types in the game's files that these fields do not use up exactly.

### C34

- claim: `NiBSplineData` has two lists, each with its number as 32 bits: whole numbers of 32 bits as floats, and compressed ones of 16 bits with a sign. All curves of a file may share it. A handle is the place in the list of the first number of a curve, whose points lie one after the other, each with all its numbers.
- tag: documented
- source: https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiBSplineData-class.html
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A curve of the game that runs past the end of its list when it is read this way.

### C35

- claim: A compressed number stands for the offset plus half the range times the number divided by 32,767.
- tag: documented
- source: https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiBSplineData-class.html
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A turn in the game's files whose four numbers, read this way, are far from length 1.

### C36

- claim: The curve is an open uniform B-spline. The number of its points is the number of frames plus the degree minus one.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compressed animation of the game that does not begin at its first point.

### C37

- claim: The degree is 3, so that a curve begins at its first point and ends at its last, and each place on it depends on four points.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the pages use the word degree and give no number. Request: nif-spline-degree
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A test animation with one point away from the others that moves the node over more or fewer than four pieces of the time.

### C38

- claim: A text with the name `Prn` at the root of a model names a bone of a figure. Hair, eyes, beards and brows, and many hats without a skin, name the bone of the head, and the small computer on the arm names `Bip01 L ForeTwist`. No model with a skin has such a text.
- tag: observed
- source: observation:person-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation. That the whole model hangs from this bone follows from its name and its values and is a guess
- tried: rung 1: the pages describe the type of the block and not this name. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A model without a skin whose text names one bone and that is drawn at another one.

### C39

- claim: In the movements of people, the track of the accumulation root `Bip01` begins at the origin without a turn and has nothing but the way that is walked, and the track of the node `Bip01 NonAccum` below it has the height, the turn and the sway. At rest it is the other way around: the root has the height and a quarter turn, and the node below it nothing. A movement in which nobody walks has no track for the root. So a root without a track is at the origin while such a movement plays, and not at rest.
- tag: observed
- source: observation:person-files-counted
- method: read in the owner's data files of both games: the skeleton, the movement to stand, and the walks of men, women and children and the run of men. The last sentence follows from these numbers: any other reading has a person a metre above the ground and turned to the side
- tried: rung 1: the pages say that the accumulation root takes the movement that adds up, and not what is left on it. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A movement of people whose root has a height in its track, or whose node below it has none.

## Open questions

- Where the game puts a vertex of a skin: `nif-skin-vertex-place`.
- How the partitions, their corners and the list of body parts belong together: `nif-skin-partition-numbers`.
- What a track does outside its keys and without a value: `nif-track-without-value`.
- Which tangent is which, and their unit: `nif-key-tangents`.
- The curve of kind 3 at uneven times and at its ends: `nif-key-curve-ends`.
- How a turn runs between two keys: `nif-turn-between-keys`.
- The order of the three angles, and the sense of the four numbers: `nif-angle-order`.
- The degree of a compressed spline: `nif-spline-degree`.
- What the notes of a sequence do in the game, and what sets `BSRotAccumTransfInterpolator` apart. No request yet: nothing here needs them.
