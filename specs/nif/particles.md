---
topic: particles
system: nif
status: draft
---

# Particles in mesh files

## Scope

What the public descriptions of the format say about fire, smoke, steam, sparks and dust in the mesh files of Fallout 3 and New Vegas (container version 20.2.0.7, second user version up to 34; the claims call that number the stream): the systems of particles with their data, what makes the particles, what changes them, and the controllers of all that. Two more controllers are here because they come with such effects: the one that shows and hides a thing, and the one that shows a row of pictures. The properties of a system are those of a shape and are in [surfaces](surfaces.md).

The spec is about what a file says. How particles move by it is said by no page to the point where one could build it, and belongs to whoever moves them. A few hypotheses on it are here, because the names of the reader rest on them.

## Sources

Nothing is quoted from them. The first is a data file with the fields of each block; names, orders, sizes and numbers were taken from it, and none of its wording.

| Page | Address | Read |
| --- | --- | --- |
| NifTools, the description of the format (GPL-3.0), revision 292bb940 | https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml | 2026-12-26 |
| PyFFI, the pages of NiPSysData, NiPSysModifier, NiPSysEmitter, NiPSysGravityModifier, NiPSysRotationModifier and their neighbours. An older edition of the same description, without `BSPSysSubTexModifier` and `BSPSysLODModifier`. | https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiPSysData-class.html and its neighbours | 2026-12-26 |
| GECK Wiki, GetNiPSysModifierValue and GetParticleEmitterSpawnRate, two functions of JohnnyGuitar NVSE (saved copies) | https://geckwiki.com/index.php?title=GetNiPSysModifierValue&oldid=40597 and https://geckwiki.com/index.php?title=GetParticleEmitterSpawnRate&oldid=40595 | saved 2026-11-21 |

The two functions name the same numbers of an emitter as C28 and C29: the order, whether it is active, speed, declination, planar angle, colour, radius and life with their variations, and the width, the height and the depth of a box.

These pages may settle C10 to C41. Their sites refuse automated requests, and they were not read: "NiParticleSystem" and "NIF Block Types" of the [GECK Wiki](https://geckwiki.com/), and "Working With Nifs 401 : Particles" of the [Construction Set wiki](https://cs.uesp.net/wiki/).

## What is read of each kind of block

"Named" means that the rest is there without it, and the reader says so with the block and the reason.

| Kind of block | What the reader does |
| --- | --- |
| The three systems, their data and `BSMasterParticleSystem` (C1 to C6) | Read |
| Every modifier of C12 to C30 with the things to bump into, and `NiColorData` | Read |
| Every controller of C34 to C37 | Read, with its curves |
| `NiVisController` of a node, a shape or a system; `NiFlipController` of a shader | Read, with their curves (C39 and C41) |
| Nodes and shapes | Read as far as particles need them: name, place, what is above, whether it is hidden; the triangles of a shape that particles leave or look like |
| `NiPSysTrailEmitter`, `NiPSysPartSpawnModifier` and every other modifier: the description gives them to other games | Named as unknown |
| Every other controller | Named as movement |
| A block that is too short, too long, has a number that is none or that has no meaning, or a link to something that is not of the kind that its field asks for | Read as far as it goes, and named as damaged. A number that is none is what the description gives as its default; a number without a meaning stays |
| A modifier that is twice in one list, a chain of colliders or of controllers that comes back to itself | There once, and what goes back is named |
| A tree that comes back to itself, a node or a shape without its fields, a place that is no number | The file is refused, as the reader of models does it |
| The same in the model of a single particle | Named, and that model is not there |

## Limits

A number that a file claims never decides how much memory is taken: no list is made before its bytes are there. Each modifier is read once, however many others name it, so two that name each other end the way. Several systems can name one block, and what is read of it counts each time against the 64 MiB that the particles of one file may take.

## Systems and their data

### C1

- claim: A system of particles is a thing of the tree, like a shape: `NiParticleSystem`, `NiMeshParticleSystem` or `BSStripParticleSystem`. All three have the same fields: those of a shape with its links to data, to a skin and to properties, then one byte (C9) and a list of links to its modifiers with 32 bits for their number.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C2

- claim: The data of a system, `NiPSysData`, begin with the fields that the vertices of a shape have, where the number of vertices is the most particles: a number of a group, the most particles (16 bits), two bytes on how lists are kept, whether there are places, 16 flags, whether there are normals, a ball around everything (three numbers and a radius), whether there are colours, 16 bits on how the lists change, and a link to more data. Behind them: whether each particle has a radius, how many particles are active (16 bits), whether each has a size, a turn, the angle of a turn, the axis of a turn, the number of a picture; the number of pictures (8 bits) with four numbers for each; and whether each has a speed of its turn. In files of these games the lists that those answers are about are not there, whatever the answer is.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C3

- claim: Below stream 34 the data have the lists of a shape itself for each of the most particles: the places (12 bytes each), the normals (12), with bit 12 of the flags two more directions for each normal (24), the colours (16), and with bit 0 of the flags a place in the texture (8). From 34 on they are not there. The lists that only particles have are in no file of these games.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C4

- claim: `NiMeshPSysData`, the data of particles that are models, have behind that: the size of a store of models (32 bits), whether it is filled when the file is read, a list of numbers for its generations with 32 bits for their count, and a link to a node with the models.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C5

- claim: `BSStripPSysData`, the data of strips, have behind the fields of C2: the most points of a strip (16 bits), the size of its beginning and of its end, and whether its depth is drawn before it.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C6

- claim: `BSMasterParticleSystem` is a node. Behind the fields of a node it has 16 bits with the most things that make particles, usually 20, and a list of links to systems with 32 bits for their number.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C7

- claim: A system that only the list of a `BSMasterParticleSystem` names, and that is no child of any node, hangs from that node.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description gives the list and does not say whether a system in it is a child too. Request: particle-files
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file with such a system that the game draws somewhere else, or not at all.

### C8

- claim: The four numbers of a picture in C2 are where it lies in the texture, as parts of its width and height from 0 to 1: a place and a size. This reader gives them in the order of the file and does not name them.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description calls them the parts of the texture and gives no order. Request: particle-files
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file where one of the four is far above 1, or where no pair of them can be a place and the other a size.

### C9

- claim: The byte of C1 says whether particles are born into the space of the world (1, the usual) or into that of the system (0).
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A system with a 1 whose particles go along with it when it is moved.

## Modifiers

### C10

- claim: Every modifier begins with its name, a number for its place in the order of the modifiers of its system (32 bits), a link to the system that it belongs to, and one byte for whether it is active, usually 1. The usual numbers are: 0 for the one that lets particles die, 1 for `BSPSysLODModifier`, 1000 for those that make particles, 2000 for new ones from old ones, 2500 for `BSPSysStripUpdateModifier`, 3000 for most, 4000 for forces, 5000 for things to bump into, 6000 for the one that moves the particles, 6500 for what comes after that, 7000 for the space that the system takes.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C11

- claim: The modifiers of a system are applied from the lowest number to the highest, and those with the same number in the order of the list. This reader gives them in the order of the list and does not sort them.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description calls the number a priority in a chain and does not say which end is first, nor what a tie does. Request: particle-files
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A system whose particles move as if a higher number came first.

### C12

- claim: `NiPSysAgeDeathModifier` lets particles die. It has: whether one that dies gives birth to new ones (one byte), and a link to the `NiPSysSpawnModifier` that makes them.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C13

- claim: `NiPSysSpawnModifier` makes new particles from an old one, when another modifier asks for it. It has: how many generations there may be (16 bits), how likely it is, where 1 is always, the fewest and the most new ones (16 bits each), how far their speed and their way may be from those of the old one, and how long they live with a variation.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C14

- claim: `NiPSysBombModifier` pushes particles away from an object. It has: a link to the object, a direction, a number for how it gets weaker, the change of the speed, a number for the rule by which it gets weaker (0 none, 1 evenly, 2 by a power) and one for its form (0 ball, 1 cylinder, 2 plane).
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C15

- claim: `NiPSysDragModifier` slows particles down. It has: a link to an object, a direction, how much of the speed goes (usually 0.05), up to which distance it is whole, and where it is gone. The usual two distances are the largest number there is, so they have no end.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C16

- claim: `NiPSysGravityModifier` pulls particles. It has: a link to an object, a direction, a number for how it gets weaker, its strength, a number for its form (0 along the direction, 1 to the object, 2 without a meaning), how much chance there is in it and the size of that, and from stream 17 on one byte for whether its direction is one of the world.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C17

- claim: `NiPSysGrowFadeModifier` has: how long particles grow after their birth, which generation does (16 bits), how long they shrink before their death, which generation does (16 bits), and from stream 34 on a number that their size is multiplied with.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C18

- claim: `NiPSysRotationModifier` turns particles. It has: a speed in radians for each second with a variation, an angle in radians with a variation, whether some turn the other way, whether each gets an axis by chance, and the axis for when it does not. A variation spreads both ways: from the number less the variation to the number and the variation.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C19

- claim: `NiPSysColorModifier` has a link to a block with the keys of a colour, `NiColorData`.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C20

- claim: `BSPSysSimpleColorModifier` changes the colour with three colours. It has: until when a particle appears (usually 0.1), from when on it vanishes (usually 0.9), the end and the start of the first change of colour, the end and the start of the second one, and three colours of red, green, blue and alpha.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C21

- claim: `BSPSysSubTexModifier` shows the pictures of C2 one after the other. It has seven numbers: the first picture, how far it may be from that (usually 64), the last picture (usually 63), where it begins again, how far it may be from that, a count of pictures (usually 30), and how far it may be from that. What the count is about is not said.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C22

- claim: `NiPSysPositionModifier`, which moves the particles by their speed, has nothing but the fields of C10. `NiPSysBoundUpdateModifier`, which works out the space of the system, has 16 bits for how many particles it passes over for each that it looks at.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C23

- claim: `NiPSysMeshUpdateModifier`, for particles that are models, has a list of links to the models with 32 bits for their number. `BSPSysHavokUpdateModifier` has the same and a link to one more modifier.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C24

- claim: `BSPSysInheritVelocityModifier` has a link to an object, a chance (usually 100), how much of the speed of the object a particle takes over (usually 0.5) and a variation. `BSParentVelocityModifier` has one number for how that gets weaker.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C25

- claim: `BSWindModifier` has one number, the strength (usually 0.25). `BSPSysRecycleBoundModifier` has the middle and the size of a box, three numbers each, and a link to an object. `BSPSysLODModifier` has four: where it begins (usually 0.1) and ends (0.7), how much of the births is left there (0.2) and how much of the size (1). `BSPSysScaleModifier` has a list of sizes with 32 bits for their number. `BSPSysStripUpdateModifier` has the time of one step in seconds (usually one thirtieth).
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C26

- claim: A field of a force has behind the fields of C10: a link to an object, its strength, how it gets weaker, whether it ends (one byte) and where. Then `NiPSysVortexFieldModifier` and `NiPSysGravityFieldModifier` have a direction; `NiPSysDragFieldModifier` whether it has a direction, and the direction; `NiPSysTurbulenceFieldModifier` how often it changes; `NiPSysAirFieldModifier` a direction, how soon particles are as fast as the air, how much of the speed of the object is added, whether its turn counts, whether only the part of the speed along the direction counts, whether it becomes wider, and how much; `NiPSysRadialFieldModifier` how it gets weaker.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C27

- claim: `NiPSysColliderManager` has a link to the first thing that particles bump into. Each such thing has: how much of its speed a particle keeps (usually 1), whether one that bumps into it gives birth to new ones, whether it dies, a link to the `NiPSysSpawnModifier` that makes them, a link back to the manager, a link to the next thing, and one to the object whose place it has. `NiPSysPlanarCollider` then has a width, a height and the directions of both; `NiPSysSphericalCollider` a radius.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

## What makes particles

### C28

- claim: A modifier that makes particles has behind the fields of C10: a speed, a declination, a planar angle, each with a variation; the colour of a new particle; its radius and its life, each with a variation.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C29

- claim: `NiPSysBoxEmitter` then has a link to a node and a width, a height and a depth; `NiPSysCylinderEmitter` the link, a radius and a height; `NiPSysSphereEmitter` the link and a radius; `BSPSysArrayEmitter` the link only: it spreads particles evenly along the lines between that node and the nodes below it.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C30

- claim: `NiPSysMeshEmitter` has a list of links to meshes with 32 bits for their number, a number for the first way of a particle (0 along the normal, 1 by chance, 2 along the axis), one for from where on the mesh it comes (0 vertices, 1 middles of triangles, 2 middles of edges, 3 anywhere on a triangle, 4 anywhere on an edge) and the axis.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C31

- claim: The declination and the planar angle are in radians.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says it of the turn of C18 and not of these two. Request: particle-files
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Files whose angles are far above 6.3, or by far most of them whole numbers of degrees.

### C32

- claim: Every variation of C28 spreads as the one of C18 does: from the number less the variation to the number and the variation.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says it of the turn of a particle only; whoever moves the particles asks for it with a capture
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A system without any other modifier whose particles are all faster than its speed.

### C33

- claim: The width, the height and the depth of a box lie along the first, the second and the third axis of its node, which is its middle; a cylinder stands along the third one.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description names the numbers and no axis; whoever moves the particles asks for it with a capture
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A box with one long side whose particles come from another line.

## What changes with the time

### C34

- claim: The controllers of a system hang from it in a chain, as those of a property do (surfaces, C40). One of a modifier has behind the link to its curve the name of the modifier, by which it is found.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C35

- claim: `NiPSysEmitterCtlr` drives the birth of particles: the curve is the rate of the births, and behind the name it has a link to a second curve, whether the emitter is active. `BSPSysMultiTargetEmitterCtlr` has the same, then 16 bits with the most emitters and a link to a `BSMasterParticleSystem`.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C36

- claim: `NiPSysModifierActiveCtlr` switches a modifier on and off. These drive one number of a modifier: `NiPSysEmitterSpeedCtlr`, `NiPSysEmitterDeclinationCtlr`, `NiPSysEmitterDeclinationVarCtlr`, `NiPSysEmitterPlanarAngleCtlr`, `NiPSysEmitterPlanarAngleVarCtlr`, `NiPSysEmitterInitialRadiusCtlr`, `NiPSysEmitterLifeSpanCtlr`, `NiPSysGravityStrengthCtlr`, `NiPSysFieldMagnitudeCtlr`, `NiPSysFieldAttenuationCtlr`, `NiPSysFieldMaxDistanceCtlr`, `NiPSysAirFieldAirFrictionCtlr`, `NiPSysAirFieldInheritVelocityCtlr`, `NiPSysAirFieldSpreadCtlr`, `NiPSysInitialRotSpeedCtlr`, `NiPSysInitialRotSpeedVarCtlr`, `NiPSysInitialRotAngleCtlr`, `NiPSysInitialRotAngleVarCtlr`. None has a field besides those of C34.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C37

- claim: `NiPSysUpdateCtlr` keeps a system going, and `NiPSysResetOnLoopCtlr` starts it anew when its own time begins again. Both have only the fields that every controller has, without a link to a curve.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C38

- claim: The rate of C35 is a number of particles for each second.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description calls it a rate; a page of the GECK Wiki on the function that reads it says no unit either; whoever moves the particles asks for it with a capture
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A system with a steady rate that makes clearly more or fewer.

## Shown, hidden, and a row of pictures

### C39

- claim: `NiVisController` hangs from a node, a shape or a system and says when that is shown. Behind the fields of every controller it has a link to a curve of yes and no.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C40

- claim: What it says counts for all that is below, and for as long as it runs it counts in place of the flag that hides the thing (bit 0 of its flags).
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description says that it is about the visibility of a thing, and nothing of the flag. Request: particle-files
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A thing with the flag and such a controller that never appears, or one below it that stays.

### C41

- claim: `NiFlipController` hangs from a property and changes one of its textures. Behind the fields of every controller it has a link to a curve of numbers, the slot of the texture (32 bits: 0 the base, 4 the glow) and a list of links to `NiSourceTexture` with 32 bits for their number. The number of the curve picks the entry.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

### C42

- claim: The slot of C41 is one of `NiTexturingProperty`. On a shader, slot 0 is its first texture, and the entry is the whole number at or below the one of the curve, counted from 0.
- tag: hypothesis
- source: none
- method: none: no source states it
- tried: rung 1: the description names the slots for the older property only, and says nothing of rounding. Request: particle-files
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file of the games with such a controller on a shader and another slot than 0.

### C43

- claim: `NiSourceTexture` begins as a property does. Then it has: whether the picture is a file of its own (one byte), the path as an entry of the texts of the file, a link to pixels, three numbers that ask for a kind of picture, and three bytes. Both ways of the first byte have the same fields in this version.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up exactly.

## Fallout 3 and New Vegas

### C44

- claim: All of these blocks are described alike for both games. The fields depend on the stream and not on the game, so one reader serves both.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of one of the games that reads only by a rule for the other.

## Open questions

- In which order the four numbers of a picture come (C8).
- What the count of C21 is about: pictures for each second, or pictures for a life.
- What the most particles of C2 do when the births ask for more.
- What the answers of C2 on lists that are not there are for. The reader gives them and nothing of it needs them.
- What the names of the two halves of C20 are for a particle that lives longer than its colours.
- What the generations of C4 count, and whether the link of C4 or the list of C23 decides how a particle looks when they differ.
- What the most emitters of C6 and of C35 do.
- Whether a system that is hidden still makes particles.
- What another modifier is for in `BSPSysHavokUpdateModifier`.
- Nodes for effects of a plugin record (`BSValueNode` with a number of an addon) are not here: the number is in the file, and what stands there is in the record.
