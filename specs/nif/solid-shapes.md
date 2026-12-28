---
topic: solid-shapes
system: nif
status: draft
---

# Solid shapes in mesh files

## Scope

What the public descriptions of the format say about the blocks of a mesh file that a body can bump into, in the files of Fallout 3 and New Vegas (container version 20.2.0.7, second user version up to 34): the bodies with their layer, their weight and the way they may move, and their shapes with their place and their material. The container, the tree of nodes and what is drawn are in the [README](../../crates/nvdata-nif/README.md) of `nvdata-nif`.

Left out are what a body does when it meets a shape, which layers meet, how a thing moves that is pushed, ragdolls, what a joint does with its bodies, and bodies that only notice what enters them.

The sources are about the files. What the game does with them is a hypothesis wherever no page says it, and each of those has an observation request.

## Sources

Nothing is quoted from them. The first is a data file with the fields of each block; names, orders, sizes and numbers were taken from it, and none of its wording.

| Page | Address | Read |
| --- | --- | --- |
| NifTools, the description of the format (GPL-3.0), revision 292bb940 | https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml | 2026-12-25 |
| NifTools, the Blender add-on: collision settings and collision objects | https://blender-niftools-addon.readthedocs.io/en/latest/user/features/collisions/collision_settings.html and https://blender-niftools-addon.readthedocs.io/en/latest/user/features/collisions/collision_objects.html | 2026-12-25 |
| Microsoft, triangle strips | https://learn.microsoft.com/en-us/windows/win32/direct3d9/triangle-strips | 2026-12-25 |
| PyFFI, the pages of bhkRigidBody, bhkBoxShape, bhkPackedNiTriStripsShape, bhkConvexTransformShape and bhkCollisionObject. They name the fields and say nothing of a unit. | https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.bhkRigidBody-class.html and its neighbours | 2026-12-25 |
| GECK Wiki, GetCollisionObjProperty (saved copy). It says the same of the weight (C8). | https://geckwiki.com/index.php?title=GetCollisionObjProperty&oldid=40262 | 2026-12-25 |

Three pages refuse automated requests and were not read: [Units](https://geckwiki.com/index.php/Units) and [NIF Block Types](https://geckwiki.com/index.php?title=NIF_Block_Types) of the GECK Wiki, and [Unit](https://ck.uesp.net/w/index.php?title=Unit) of the Creation Kit wiki, which is about a later game. They may settle C11.

## What is read of each kind of block

"Left out" means that the reader names the block with the reason and goes on. "Refused" means that nothing is read of the shapes of the file.

| Kind of block | What the reader does |
| --- | --- |
| `bhkCollisionObject`, `bhkRigidBody`, `bhkRigidBodyT` | Read |
| `bhkBoxShape`, `bhkSphereShape`, `bhkCapsuleShape`, `bhkConvexVerticesShape`, `bhkMultiSphereShape` | Read. Each ball of the last one is a shape of its own |
| `bhkTransformShape`, `bhkConvexTransformShape`, `bhkListShape`, `bhkConvexListShape` | Read: the shapes in them, with their place |
| `bhkMoppBvTreeShape` | The shape in it is read. The search tree is passed over; a scale other than 1 is named |
| `bhkPackedNiTriStripsShape` with `hkPackedNiTriStripsData`, `bhkNiTriStripsShape` with `NiTriStripsData` | Read. Points in the short form are left out (C32) |
| `bhkBlendCollisionObject` | Left out: the bodies of bones. Another reader has them, see [joints](joints.md) |
| `bhkPCollisionObject`, `bhkSPCollisionObject`, `bhkSimpleShapePhantom`, `bhkAabbPhantom` | Left out: not solid |
| `bhkBallAndSocketConstraint`, `bhkHingeConstraint`, `bhkLimitedHingeConstraint`, `bhkPrismaticConstraint`, `bhkRagdollConstraint`, `bhkStiffSpringConstraint`, `bhkMalleableConstraint`, `bhkBreakableConstraint`, `bhkBallSocketConstraintChain` that a body names | Read: which two bodies, where, and the line of a hinge. A damaged one is left out by name, and the bodies are there without it |
| Every other kind of joint, and the joints of a body that is not read | Left out: the bodies are there without it |
| `bhkCylinderShape`, `bhkPlaneShape`, `NiCollisionData`, and every kind that is not in this table | Left out: not known to the reader |
| A shape that is mirrored, stretched or scaled to nothing, a body whose turn is none, a shape without a size, a point or a triangle | Left out, each with its reason. A turn may be a hundredth off, in the lengths and the angles of its rows or in the length of its four numbers |
| A block of a kind that is read, but damaged: too short, too long, a number that is none or above a thousand million, a size below 0, a link or a corner to what is not there, a triangle in two pieces, a shape that contains itself | Refused, with the number of the block |

## Bodies

### C1

- claim: A node or a drawn shape names one block that joins a body to it. That block has a link back to the node, 16 bits of flags and a link to the body: 10 bytes. Bit 0 of the flags says that it is active, and is the only one set as a rule.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C2

- claim: There are four kinds of such blocks: the usual one, `bhkCollisionObject`; `bhkBlendCollisionObject` with two more numbers, for the bones of a skeleton; and `bhkPCollisionObject` and `bhkSPCollisionObject`, for bodies that nothing bumps into and that only notice what enters them.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game in which a wall hangs from one of the last two.

### C3

- claim: A body, `bhkRigidBody`, has in this order: a link to its shape; a filter of 4 bytes (C7); 20 bytes on how it is searched for; 4 bytes on how it answers a bump; 4 unused bytes, the filter once more, and 12 bytes that say the same as before or nothing; a move of four numbers; a turn of four numbers; its speed and its turning speed, four numbers each; twelve numbers on how its weight is spread; its middle, four numbers; its weight; two numbers on how it slows down; how it slides; how it springs back; its two highest speeds; how deep it may sink in; one byte each for the way it moves, for two settings on when it comes to rest, and for the care its bumps take; 12 unused bytes; the number of its joints as 32 bits with a link to each; and 32 bits that say whether the wind moves it: 1 says that it does. Without joints this is 236 bytes.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C4

- claim: `bhkRigidBodyT` has the same fields as `bhkRigidBody`. Only it stands at its move and its turn. A plain body ignores both.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plain body of the game that stands beside its node by its own move.

### C5

- claim: The turn of a body is stored as x, y, z and w. The turn of an animation has w first.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A body of the game without a turn whose fourth number is not 1.

### C6

- claim: The four numbers of a body's turn turn a vector counter-clockwise about (x, y, z), seen from its tip, as the nine numbers of a node do when each coordinate is a row times the vector.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description names the fields and not the way they turn. Request: nif-solid-body-turn
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A turned body of the game that fits what is drawn only when it is turned the other way.

### C7

- claim: A filter has a layer of 8 bits, flags of 8 bits and a group of 16 bits. The flags hold a part of the body in bits 0 to 4 when the layer is 8, bit 5 for a scaled search tree, bit 6 for no collision, and bit 7 for a linked group. The layers of Fallout 3 and New Vegas are: 0 not identified, 1 static, 2 static with an animation, 3 transparent, 4 clutter, 5 weapon, 6 projectile, 7 spell, 8 body of a creature or a person, 9 trees, 10 props, 11 water, 12 trigger, 13 terrain, 14 trap, 15 not solid, 16 cloud trap, 17 ground, 18 portal, 19 small debris, 20 large debris, 21 room for sound, 22 zone of an actor, 23 zone of a projectile, 24 gas trap, 25 shell casing, 26 small transparent, 27 invisible wall, 28 small transparent with an animation, 29 dead body, 30 the body that walks, 31 box to avoid, 32 collision box, 33 camera, 34 door detection, 35 to 42 kinds of search for the camera, items, sight, paths, two of its own, explosions and dropping, 43 none.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game with a layer above 43.

### C8

- claim: One byte says how a body may move: 0 not valid, 1 freely, 2 to 5 freely with one of two ways to spread its weight, each also in a softer form, 6 only where an animation puts it, 7 not at all, 8 freely as a thin box, 9 as the body of someone who walks. Another says how much care its bumps take: 0 chosen by the way it moves, 1 fixed, 2 put by an animation, 3 debris, 4 moving, 5 one that may never sink in, 6 bullet, 7 free for use, 8 someone who walks, 9 put by an animation and telling of it. The weight is in kilograms, and 0 means that nothing can move the body.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A thing of the game with a weight of 0 that a shot moves.

### C9

- claim: A body names joints. Each is a block of its own that holds two bodies together: a hinge, a hinge with limits, a ball joint, a slide, a spring, a ragdoll joint, or one that can break or give way around another.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A body of the game whose list names a block that is no joint.

### C10

- claim: The shapes of a body hang from the node that names it: they go through its place and those of all nodes above it, scales included.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says which node a body belongs to and not in which space its numbers are. Request: nif-solid-place
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game with a body on a node far from the root, whose shapes fit what is drawn only without the place or the scale of that node.

## The unit

### C11

- claim: One unit of length in the blocks of a body and of its shapes is 7 units of the plugin files. This holds for places, moves, sizes, radii and points, except for the points of C34.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: neither the description nor the pages of the add-on and of PyFFI give a unit. Three pages of wikis refuse automated requests (see Sources). In summaries of a web search several projects name 7 for this game, and a page on a later game a number ten times 6.999125. None of those was opened. Request: nif-solid-unit
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game whose solid shape fits what is drawn with another number.

## What a shape is made of

### C12

- claim: A material is a number of 32 bits. 0 stone, 1 cloth, 2 dirt, 3 glass, 4 grass, 5 metal, 6 organic, 7 skin, 8 water, 9 wood, 10 heavy stone, 11 heavy metal, 12 heavy wood, 13 chain, 14 bottle cap, 15 elevator, 16 hollow metal, 17 sheet metal, 18 sand, 19 broken concrete, 20 vehicle body, 21 solid and 22 hollow part of a vehicle, 23 barrel, 24 bottle, 25 soda can, 26 pistol, 27 rifle, 28 shopping cart, 29 lunch box, 30 baby rattle, 31 rubber ball. With 32 added it is that of a platform, with 64 added that of stairs, and with 96 added both.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh of the game with a material above 127.

## Shapes without a hollow

### C13

- claim: A ball, a box, a capsule and a hull each begin with their material and a radius. For a ball and a capsule the radius is their size. For a box and a hull it is a thin skin around them, 0.05 as a rule.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hull of the game whose radius is as large as the hull.

### C14

- claim: The skin of a box, of a hull and of a mesh lies outside of what their numbers say. So a box is thicker by its radius on every side.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says that the skin serves as the surface and not whether a tool takes it off the size first. rung 2: the files have the numbers, and a skin of 0.35 units is smaller than the distance between a wall and its solid shape. Request: nif-solid-shell
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A body that stands on a box with a thick skin at the height of the box without it.

### C15

- claim: A ball, `bhkSphereShape`, has nothing more. Its middle is the origin.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C16

- claim: A box, `bhkBoxShape`, goes on with 8 unused bytes, half of its length along X, Y and Z, and one unused number. Its middle is the origin.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C17

- claim: A capsule, `bhkCapsuleShape`, goes on with 8 unused bytes, and two times a point of three numbers and the radius once more.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C18

- claim: A hull, `bhkConvexVerticesShape`, goes on with 24 bytes that a file does not need, the number of its points as 32 bits, four numbers for each of which the last is 0, the number of its planes as 32 bits, and four numbers for each: the direction to the outside and the distance to the origin. The planes follow from the points.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C19

- claim: `bhkMultiSphereShape` is several balls: the material, 12 bytes that a file does not need, their number as 32 bits, and for each a middle and a radius. There are 8 at most.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

## Shapes in shapes

### C20

- claim: `bhkTransformShape` and `bhkConvexTransformShape` turn and move another shape. Both have a link to it, a material, a radius, 8 unused bytes and sixteen numbers of a matrix: first the first column from top to bottom, then the second, the third and the fourth.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C21

- claim: The matrix is multiplied with a vector on its right. So the first three numbers of its fourth column are the move, and the others of its first three rows are a turn without a scale. The fourth row says nothing.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description gives the order of the sixteen numbers and not on which side the vector stands. Request: nif-solid-matrix
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A turned shape of the game that fits what is drawn only with rows and columns exchanged.

### C22

- claim: `bhkListShape` is several shapes: their number as 32 bits, a link to each, a material, 24 bytes that a file does not need, and a list of filters with its number, all 0 as a rule. It has 256 shapes at most. `bhkConvexListShape` is the same for shapes without a hollow: their number, the links, a material, a radius, 8 bytes nobody has explained, 12 bytes that a file does not need, one byte and one number that make a search faster. It has 255 at most.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C23

- claim: What a body stands on is made of the material of the innermost shape. Those of a list and of a turned shape around it do not count.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description warns that a list can give the wrong sound and does not say which material wins. rung 2: the files have all of them and not which one counts. Request: nif-solid-material
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The game says the material of the list for a box in a list.

### C24

- claim: `bhkMoppBvTreeShape` is a search tree around a shape that has very many parts: a link to it, 12 unused bytes, a scale that is 1 as a rule, the length of the tree as 32 bits, four numbers of its origin and its step, and the tree. The tree makes a search faster and adds nothing to the shape.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C25

- claim: The scale of the tree belongs to the tree. The shape in it stays as it is.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has the field and no word on it. The reader names a tree with another scale. Request: nif-solid-mesh-scale
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game with another scale than 1 there, whose shape fits what is drawn only when it is scaled.

## Meshes of triangles

### C26

- claim: `bhkPackedNiTriStripsShape` has 4 bytes for the user, 4 unused bytes, a radius, 4 unused bytes, a scale of four numbers, the radius and the scale once more, and a link to its data. The scale is 1, 1, 1 and 0 as a rule.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C27

- claim: Each point of the mesh is multiplied by the scale, axis by axis.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has the field and no word on it. Request: nif-solid-mesh-scale
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game with another scale than 1, whose points fit what is drawn without it.

### C28

- claim: `hkPackedNiTriStripsData` has the number of its triangles as 32 bits; for each three point numbers of 16 bits and 16 bits on how it goes on into its neighbours; the number of its points as 32 bits; a byte that says whether they are in a shorter form; the points, three numbers of 32 bits each, or of 16 bits in the shorter form; the number of its pieces as 16 bits; and the pieces.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C29

- claim: A piece of such a mesh has a filter, the number of points that belong to it as 32 bits, and a material.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C30

- claim: The points of the pieces follow each other in the order of the pieces, and no triangle has corners in two pieces.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description gives a number of points and no first point. Request: nif-solid-pieces
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game in which the points of all pieces together are more or fewer than the points, or a triangle lies in two pieces.

### C31

- claim: The filter of a piece counts for that piece, and that of its body does not.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has both and does not say which one wins. The reader gives both. Request: nif-solid-pieces, which counts how often they differ
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A thing of the game with two different ones that behaves by the filter of its body.

### C32

- claim: No mesh of the game has its points in the shorter form.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description names it as numbers of 16 bits and doubts that they are the usual ones. So the reader names such a mesh and gives no points. Request: nif-solid-packed-points
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game with that byte set.

### C33

- claim: `bhkNiTriStripsShape` is a mesh in the blocks of what is drawn: a material, a radius, 20 unused bytes, 4 bytes on how its memory grows, a scale of four numbers, the number of its meshes as 32 bits with a link to a `NiTriStripsData` for each, and a list of filters with its number, one for each mesh.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C34

- claim: The points of a `NiTriStripsData` are in units of the plugin files here too, as they are where it is drawn. Its radius is in the unit of C11.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says that the block of drawn meshes is used and gives no unit. The summary of a web search names the same doubt in another project; it was not opened. Request: nif-solid-strips-unit
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of the game with such a shape that fits what is drawn only seven times as large.

### C35

- claim: Each of these points is multiplied by the scale of the shape, axis by axis.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: as for C27. Request: nif-solid-mesh-scale
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: As for C27.

### C36

- claim: Its strips give triangles as those of a drawn mesh do: each corner from the third on makes a triangle with the two before it, the direction changes from one to the next, and a triangle with a corner twice is none.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description of the format has the strips and does not say how to go through them. The page of Microsoft says it of the strips that Direct3D 9 draws. That solid ones go the same way is a guess. Request: nif-solid-triangle-side
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Neighbours in a solid strip of the game that lie on drawn triangles and go round in opposite directions.

### C37

- claim: The corners of a solid triangle go round counter-clockwise when they are seen from its front, as those of a drawn one do.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description does not say which side is the front, nor whether it matters. The reader keeps the order of the file. Request: nif-solid-triangle-side
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Most solid triangles of the game that lie on a drawn one go round the other way.

## Joints

### C39

- claim: A joint begins with the number of its bodies as 32 bits, which is always 2, a link to each, and 32 bits on when it is worked out: 16 bytes.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A joint of the game with another number there.

### C40

- claim: Behind that, a joint has vectors of four numbers, of which some are the points where it holds the first and the second body, each in the space of that body. A ball has the two points. A spring has the two points and its length. A hinge has for each body its line, two directions across it and the point, so the points are the fourth and the eighth vector and the lines the first and the fifth. A hinge with limits has the same, its two angles and how hard it turns. A slide has its way, a direction to turn about, one across it and the point for each body, its two ends and how hard it goes. A ragdoll joint has four vectors for each body with the point as the last, and six numbers. The last three end with what drives them: a byte for its kind, and 0, 25, 18 or 17 bytes for the kinds 0 to 3. In files up to the second user version 16 nothing drives them, a hinge with limits has seven vectors (the point, the line and two more, then the point, the line and one more), and a ragdoll joint six (the point and two more, for each body).
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A joint of the game that these fields do not use up exactly.

### C41

- claim: `bhkMalleableConstraint` and `bhkBreakableConstraint` have the 16 bytes of C39, the number of a kind (0 ball, 1 hinge, 2 hinge with limits, 6 slide, 7 ragdoll joint, 8 spring, and 13 for one that gives way in one that breaks), the 16 bytes once more, and the fields of that kind. One that gives way ends with its strength, and one that breaks with 5 bytes. The bodies of the outer 16 bytes are the ones that are held.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has these fields, and does not say which of the two pairs counts. Rung 2: observation:wind-model-counts has 191 such joints in the two games, all of which these fields use up, and did not look at the pairs
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A joint of the game that names two pairs of bodies, of which the inner one fits what is drawn.

### C42

- claim: `bhkBallSocketConstraintChain` is a row of balls: the number of its points as 32 bits, the points, four numbers on how stiff it is, the number of its bodies as 32 bits, a link to each, and the 16 bytes of C39. It has two points for each link and one body more than links.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A chain of the game whose numbers do not fit so.

### C43

- claim: The first two points of a chain hold its first and its second body, the next two the second and the third, and so on. The points of all joints are in the unit of the physics (C11), and go through the place of their body as its shapes do.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description names the fields and no unit. Rung 2: observation:wind-model-counts finds the two points less than a unit from each other in 635 of 686 joints, which fits the unit, and no chain
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A joint of the game whose two points are far from each other when both bodies are at rest.

### C44

- claim: A body with 0 in its last 32 bits (C3) is not moved by the wind. Numbers other than 0 and 1 have no known meaning.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description gives only the meaning of 1. The reader keeps the number. Rung 2: observation:wind-model-counts finds 0 in 33,697 bodies, 1 in 10 and no other number
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A body of the game with a 0 there that the wind moves.

## Hidden nodes

### C38

- claim: The shapes on a node that the file says not to show are as solid as others.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description has no word on it. The reader says for each body whether its node is hidden. rung 2: the files have the flag and not what it does. Request: nif-solid-hidden
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A body falls through a box on a hidden node.

## Open questions

- Which layers meet, and whether the layer, the way of moving or the weight decides that a thing stands still when they do not agree. The reader passes them on.
- What bit 6 of the flags of a filter does (C7), and what a body does whose joining block is not active (C1).
- Whether meshes of the game have cylinders or planes. The reader names them.
