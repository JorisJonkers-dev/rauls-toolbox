---
topic: changing-shapes
system: nif
status: draft
---

# Shapes that change in mesh files

## Scope

What the public description of the format says about the blocks of a mesh file of Fallout 3 and New Vegas (container
version 20.2.0.7, second user version up to 34) that change the shape of a model corner by corner, as mods for flags and
cloth have them: the controller that runs the change, the shapes that it can take, and the keys of how much each of
them counts. The container, the tree of nodes and the common fields of a controller are in the
[README](../../crates/nvdata-nif/README.md) of `nvdata-nif` and in [skins and animations](skins-and-animations.md).

The sources say what a file holds. What the game does with it is a hypothesis wherever no page says it, and code that
rests on a hypothesis says so.

## Sources

Nothing is quoted from them. The first is a data file with the fields of each block; names, orders, sizes and numbers
were taken from it, and none of its wording.

| Page | Address | Read |
| --- | --- | --- |
| NifTools, the description of the format (GPL-3.0), revision 292bb940: the objects `NiGeomMorpherController` and `NiMorphData`, the structs `Morph` and `MorphWeight`, the flags `GeomMorpherFlags`, and the fields of `NiTimeController` and `NiInterpController` | https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml | 2027-01-01 |

The same pages say nothing of what the game does with these blocks, and no other public page was found that does. The
hypotheses below each say what would settle them.

## What is read of each kind of block

"Named" means that the rest is there without it, and the reader says so with the block and the reason.

| Kind of block | What the reader does |
| --- | --- |
| `NiGeomMorpherController` in the chain of controllers of a shape | Read, with its timing (C1) |
| Its data, `NiMorphData` | Read: every shape that it can take (C3) |
| The interpolator of a morph, of a kind that gives one number | Read, with its keys (C4) |
| The interpolator of a morph, of a kind that is not known or that does not give one number | Named, and the morph counts as the file says beside its link |
| Every other controller of a shape | Named as movement |
| A block that is too short, too long, has a number that is none, a link to a block that is not there or not of the kind that its field asks for, or a name that is not in the string table | Read as far as it goes, and named as damaged. A number that is none counts as none where a number belongs, and the corner or the weight that it names counts as none |
| A block that names more than the file holds | Nothing is made of what is not there: no list is made before its bytes are, and the block is named as damaged |
| A tree that comes back to itself, or a root that names a block that is not there | The file is refused, as the reader of models does it |

## Limits

A number that a file claims never decides how much memory is taken: the count of the corners of a shape and the count
of its shapes are checked against the bytes that are there before any list is made of them. The changing shapes of one
file may take no more than the 64 MiB that the reader of models allows for a thing of one file, and each mover counts
what its shapes take, and every copy besides: the name of a shape is copied for each of its controllers, and every
copy of it is paid for before it is made, so one long name that many controllers copy costs what its copies cost. The
corners of a controller are paid for as soon as they are read, before the next one.

## Claims

### C1

- claim: The controller that changes a shape is `NiGeomMorpherController`. It hangs in the chain of controllers of the
  shape, and begins with the fields that every controller of these files has: a link to the next one, 16 bits of flags,
  a frequency, a phase, a start time and a stop time, each a number of 32 bits, and a link back to the thing that it
  moves. It is marked deprecated in favour of `NiMorphMeshModifier`, which belongs to a later version of the format
  than these files.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2027-01-01
- tried: rung 1
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files that these fields do not use up, or that stands somewhere
  else than in the chain of controllers of a shape.

### C2

- claim: Behind the fields that every controller has, `NiGeomMorpherController` holds 16 bits of its own flags, a link
  to a `NiMorphData`, one byte, and then a count with, for each count, a link to an interpolator and a number of 32
  bits beside it. Nothing else belongs to it at this version of the format: the plain list of interpolator links and
  the list of unknown numbers belong to earlier versions.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2027-01-01
- tried: rung 1
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files whose bytes are not used up exactly by these fields.

### C3

- claim: `NiMorphData` holds a count of the shapes that it can take, a count of the corners of the shape that stands
  still, one byte, and then, for each shape, its name and as many vectors of three numbers of 32 bits as the shape
  has corners. All the shapes in one block have the same number of corners, which is the number of the vertices of
  the shape that stands still.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2027-01-01
- tried: rung 1
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of this type in the game's files whose bytes are not used up exactly by these fields, or
  whose shapes have another number of corners than the shape that stands still.

### C4

- claim: The interpolator that the controller names for a shape is of a kind that gives one number by the time, with
  its keys in a block of its own, as the animations of a file have them: `NiFloatInterpolator` with `NiFloatData`,
  or one of the kinds with a spline. The keys of every kind, and what they give between two of them, are the claims
  of the spec of [skins and animations](skins-and-animations.md).
- tag: hypothesis
- source: none
- method: see request
- tried: rung 1: the description of the format says that the link names an interpolator and not of which kind.
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file of the game that names another kind of interpolator for a shape, or whose keys differ from
  those that the reader of animations reads.

### C5

- claim: How much a shape counts at a time is what its interpolator gives at that time. The number of 32 bits that
  stands beside the link to the interpolator counts when there is no interpolator, or when it has no curve and no
  value of its own.
- tag: hypothesis
- source: none
- method: see request
- tried: rung 1: read the description of the format, which gives the fields and no behaviour; no public page says
  what the number beside the link is for.
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file of the game whose number beside the link differs from what the shape does, or an observation
  of the game that shows another rule.

### C6

- claim: The one byte of `NiMorphData` says what the vectors of its shapes are: when it is 1 they are the way from
  the corner that stands still, and the corner at a time is that place plus every vector as much as its shape counts;
  when it is 0 they are the place that the corner takes, and the corner at a time is the mix of the places that the
  shapes name with the place that stands still, by how much each counts. The byte is 1 in every file that the
  description knows of.
- tag: hypothesis
- source: none
- method: see request
- tried: rung 1: read the description of the format, which says that the byte is always 1 and not what it means;
  no public page says it.
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file of the game with the byte at 0, or an observation of the game that shows what the vectors
  change when it is 0.

### C7

- claim: The first bit of the 16 bits of the flags of the controller says whether the direction of each corner is
  worked out anew while the shape changes. The name of the two values of the flags is all that the description gives.
- tag: hypothesis
- source: none
- method: see request
- tried: rung 1: read the description of the format, which names the two values and says nothing of what the game
  does with them.
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An observation of the game that shows the directions of the corners of such a shape change another
  way.

### C8

- claim: The controller gives one interpolator and one number for each of the shapes of its data, in their order.
- tag: hypothesis
- source: none
- method: see request
- tried: rung 1: read the description of the format, which gives the two counts and says nothing of how they
  belong together.
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file of the game with another number of interpolators than of shapes, or an observation that shows
  another pairing.

## Open questions

- What the game does with the byte of the shapes of one block (C6): an observation of a flag of a mod, with the byte
  changed by hand, settles it.
- What the number beside the link to the interpolator is for (C5): an observation of a model of the game that has
  one settles it.
- What the one byte after the link to the data does (claim C2 names it without a meaning): the description calls it
  `Always Update` and no page says when it matters.
