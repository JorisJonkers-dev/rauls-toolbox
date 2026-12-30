# nvdata-nif

Clean-room generic reader and writer for the NIF 20.2.0.7 container, with typed shape blocks.

Part of the `nvdata` family (file formats); it came from [lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs), a clean-room terrain and object LOD
generator for Fallout: New Vegas. It is a library of that workspace: the crates are released together with one version
number, so use the same version of every crate of this repository you depend on.

```sh
cargo add nvdata-nif
```

The documentation, the contracts and the licensing map are in the repository. GPL-3.0-only.

## The static geometry of a model

`model::Model::read` gives what can be drawn of a model without knowing how it moves: its parts, each with its place in the model, its vertices and triangles, the paths of its textures, what its alpha does, and [all that its properties say](#how-a-surface-looks). `Model::to_file` makes a file from parts that were made in code, for tests and examples.

What the reader does not know is never guessed. It is left out and named in `Model::left_out` with its block and the reason: shapes that a skeleton moves, particles and every other type of block that is not known, hidden parts, movement, the bodies of the physics, properties that are not known, and those of nodes. A part whose movement or property is left out is there without it.

**A broken corner costs its triangles and nothing else.** A corner of which the place, the direction or the place in the texture is no number is in no triangle, and `Why::Broken` says of the block of the geometry how many triangles are less. The corner keeps its number, because others count by it, and is the same as a sound one in everything, also in the bones that move it, so limits and boxes are those of the others. A part of which no triangle is left is left out as an empty one. A colour that is no number costs no triangle: it is 1, and the block is named with `Why::Damaged`.

A file can come from any mod, so nothing about it is trusted. Refused are links to blocks that are not there or of another type, a tree that has a block twice (it could be a circle), a node or a shape whose place is no number, triangles without their vertices, and more than 8,192 parts, 2,097,152 vertices or 4,194,304 triangles in one model.

What it reads that way rests on these claims. The rows are those of [notices/lodwright-rs/provenance](../../notices/lodwright-rs/provenance).

| Claim | Says | Tag and source |
| --- | --- | --- |
| M1 | Bit 0 of the flags of a node or a shape hides it with all that is below it. | `[hypothesis]` |
| M2 | `BSFadeNode`, `BSMultiBoundNode`, `BSOrderedNode`, `BSValueNode` and `NiBillboardNode` are kinds of `NiNode`, so they begin with its fields. | `[documented]`: [PyFFI, NiNode](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiNode-class.html), read 2026-12-25. That they do nothing but group is a `[hypothesis]`, but for the ones that turn with the camera. |
| M3 | `BSSegmentedTriShape` is a kind of `NiTriShape`. | `[documented]`: [PyFFI, BSSegmentedTriShape](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.BSSegmentedTriShape-class.html), read 2026-12-25 |
| M4 | The nine numbers of a rotation are three rows, and a turned coordinate is a row times the vector. | `[observed]` for the shapes of LOD models: row `game-object-shape-offset`. That the places of the nodes above a shape count too is a `[hypothesis]`. |
| M5 | A set of textures has six slots: the colours, the directions with the gloss, the glow, the height, the environment and its mask. `Lighting30ShaderProperty` is a kind of `BSShaderPPLightingProperty`. | `[documented]`: [PyFFI, BSShaderTextureSet](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.BSShaderTextureSet-class.html) and [BSShaderPPLightingProperty](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.BSShaderPPLightingProperty-class.html), read 2026-12-25. Where the set is named: row `game-lod-object-block-nif`. |
| M6 | Bit 5 of the second shader flags stands for the colours of the vertices. | `[documented]`: row `nif-no-lighting-property-layout`. That they count without it too is a `[hypothesis]`: hardly a file of the games has the bit, and most have colours (claim C13 of [surfaces.md](../../specs/nif/surfaces.md)). |
| M7 | The front of a triangle is where its corners go round counter-clockwise. Bits 10 and 11 of the flags of `NiStencilProperty` say which sides are drawn, and 3 means both. | `[documented]` for the library: [PyFFI, NiStencilProperty](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiStencilProperty-class.html) and [MWSE, niStencilProperty](https://mwse.github.io/MWSE/types/niStencilProperty/), read 2026-12-25. For this game it is a `[hypothesis]`. |
| M8 | Bit 0 of the flags of `NiAlphaProperty` mixes a part with what is behind it, bit 9 tests its alpha, and bits 10 to 12 say how: from 0 on always, less, equal, less or equal, greater, not equal, greater or equal, never. | `[documented]`: row `nif-alpha-flags` for the bits; [PyFFI, NiAlphaProperty](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiAlphaProperty-class.html), read 2026-12-25, for the comparisons |
| M9 | Bit 5 of `BSXFlags` says that the file has symbols for the editor, and each of them is a node or a shape whose name begins with `EditorMarker`. The game does not show them. | `[documented]` for the bit: [NifTools, BSXFlags](https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml), read 2026-12-27. `[observed]` for the names, by reading all models in the archives of both games, 2026-12-27: 396 of 20,542 in New Vegas and 394 of 17,163 in Fallout 3 have such a name, every one of them has the bit, and of those with the bit 9 and 8 have no such name. That the game does not show them is a `[hypothesis]`. |
| M10 | Files of the games have corners with something that is no number. What is drawn without them: the triangles with such a corner, and of a colour the number itself, which is 1. | `[observed]` for the files, by reading all models in the archives of both games, 2026-12-27: 17 of 20,542 in New Vegas and 6 of 17,163 in Fallout 3. In 13 and 1 of them it is a colour, once at 564 of 1,116 corners, and in 6 and 5 a place in the texture, of at most 10 of 194 triangles. It is never the place or the direction of a corner. What the game makes of them is a `[hypothesis]`. |

## How a surface looks

`ModelPart::surface` holds every property of a shape with every field, as the file has it: the shader with its number, its 64 flags and the fields of its type, the material, the alpha, the stencil, the depth, the colours of the vertices and the four small switches. `surface::Surface` says what the numbers mean: which flag has which name, what a colour is multiplied with before it is mixed, which sides are drawn, whether a texture goes on beyond its edges. The paths of the textures stay in `ModelPart::textures`, by their slot, and `ModelPart::tangents` has the two directions of a vertex that a normal map needs.

What changes with the time is in `Surface::motions`: a texture that moves or is one of a row of pictures (`Changes::Picture`), a colour, the alpha, the strength of the glow or of the refraction, and whether the part is seen at all (`Changes::Shown`), each with its curve, its times and `SurfaceMotion::at` for its value after some seconds of the game. What shows and hides a node counts for every part below it, so each of them has it, the outermost first. A part that the file hides stays out of a `Model`, also when something would show it later; `Figure` has it with `hidden`. A part below a node that turns with the camera has that node with its place in `ModelPart::billboard`.

The three fields `unlit`, `double_sided` and `alpha` of a part are the short form of the same and mean what they did. A shape of the sky, of the menus or of tall grass now has its texture, and the sky is unlit. A part that is made in code needs no surface: it gets a plain one from them.

**Nothing is dropped in silence.** A property or a controller that is not known is named in `left_out` with `Why::Property` or `Why::Movement`, and one that is known but has more or less than its fields, or a number that is none, with `Why::Damaged`. What reads of it is there, the rest is as usual, and the part is there in every case. Only what was refused before is still refused: a shader with light, or one without, that ends before its textures, and a link to something that is no set of textures.

How the game makes a picture of all this is on no page. What is known and what is a guess is in [the spec](../../specs/nif/surfaces.md) with 50 claims and ten observation requests. The row of pictures and what shows a part are the claims C39 to C43 of [the spec of particles](../../specs/nif/particles.md). Neither game was at hand.

## A model that moves

`figure::Figure::read` gives the same parts with the tree of nodes that they hang from, and the skin of each part that bones move. A skeleton is a figure without parts. Places are not multiplied out: a node stands in the space of the one above it, and `Figure::places` works out where all of them are in a pose. A skin has its bones with their weights and their way back to the pose in which the part was bound, and its partitions with their body parts. `Skin::influences` gives the bones of each vertex, whichever of the two places in the file has the weights.

A node that turns with the camera is a plain node here, and is named with `Why::Movement`.

What it reads rests on the claims C1 to C13 and C38 of [the spec](../../specs/nif/skins-and-animations.md).

## Animations

`motion::Motion::read` gives the sequences of a file: an animation file has one as a rule, and a model may have several. A sequence has its times, its text keys and a track for each thing that it moves, found by the names of the node, the property and the controller. A track holds the keys as the file has them, of every kind, or a spline with its points still packed. An interpolator of a kind that is not known leaves its track without a movement and is named in `Motion::left_out`, and so are the notes of a sequence.

`Track::at` gives the value of a track at a time. What it promises:

- **The same track and time give the same bits on every system.** It uses only what every processor does alike: addition, subtraction, multiplication, division and its rest, rounding and the square root, in 64 bits, with one rounding to 32 bits at the end. Its sine and its arc tangent are its own (`src/motion/maths.rs`). Tests hold the bits.
- **It has no state**, so times may come in any order, and two tracks never disturb each other.
- **A track with a movement has an answer for every time.** Before the first key it is the value of the first, after the last key that of the last. For a track that was read, every number of it is finite, and a turn has length 1: the reader refuses numbers above a thousand million (`LARGEST`).
- **What the file does not say is not made up.** A track that has only a turn gives no move and no scale, and `Pose::over` keeps those of the node.

Which kind of key gives which curve is in the claims C22 to C37 of the spec. The curves are the usual ones of their names. How the game puts them together is a hypothesis in eight places, each with an observation request: which tangent is which, uneven times, the way of a turn, the order of three angles and others.

How a sequence repeats, how fast it runs and how several are mixed is the business of whoever plays it. `Sequence` only says what the file asks for.

## Where people sit

`furniture::Furniture::read` gives the marks of a model on which people sit, lie and lean: the place of each, the way that somebody looks there, and its number, which the animations ask for. `Mark::node` is where the node stands that the marks hang from. A model without marks has none, and that is no error.

What it reads rests on the claims C1 to C4 of [the spec](../../specs/nif/furniture.md). Which marks a record switches on, and where somebody is who has sat down, is the business of whoever plays the game.

## Fire, smoke and dust

`particles::Particles::read` gives the systems of particles of a model: `NiParticleSystem`, `NiMeshParticleSystem` and `BSStripParticleSystem`, each with its surface and its textures (as a shape has them), its data, its modifiers in the order of its list, and its controllers with their curves. A modifier is one of the 33 kinds that the description of the format gives to these games: what makes the particles, what ages, turns, colours, pushes and stops them, and what they bump into. Every field has the value that the file has. Where a file has one of a few numbers, the number stays and a list says what each means (`Emission::ALL`, `Decay::ALL` and others).

A block of particles names things of the model: the node that a box stands on, the mesh that sparks leave, the model of a splinter. So the reader gives the tree too, as `Particles::objects`, and each such field is a number in that list. The triangles of a shape are there when particles leave it or look like it. What shows and hides an object is in `Object::shown`, for the object where it hangs.

**Nothing is worked out.** Modifiers are not sorted by their order, angles are not turned into directions, and no particle moves. That is the business of whoever moves them. Most effects of the games have their births in a sequence of the file: `Particles::play` puts what its tracks give in the place of what the controllers have of their own. `Particles::to_file` makes a file of the same fields, for tests and tools, and reading that gives the same again.

`Model` and `Figure` are as they were: they name a system of particles in `left_out` and go on.

**Damage costs only itself.** A block that is too short, too long, or has a number that is none or a link to the wrong thing is there as far as it reads and is named in `Particles::left_out`; one of an unknown type is named and is not there. Two modifiers that name each other end the way, and so does a chain that comes back to itself. The file is refused only for what `Model` refuses too: a tree that contains itself, a node or a shape without its fields, a place that is no number; and when all that is read of it would take more than `MAX_BYTES`, which many systems can reach by naming one large block.

What is known and what is a guess is in [the spec](../../specs/nif/particles.md), and the request [particle-files](../../specs/observations/particle-files.md) counts in the games' files what the guesses rest on.

## The solid shapes of a model

`solid::SolidModel::read` gives what a body bumps into: the bodies of a model with their shapes. A body has the name of its node, its layer, how it may move, what it weighs, whether the wind moves it, and whether its node is hidden. A body that names joints has them with the two bodies that each holds, the point on each at rest, and the line of a hinge. All of that is passed on as the file has it, and what follows from it is the business of whoever moves bodies. A shape is a box, a ball, a capsule, a hull as its points, or a mesh of triangles, with its place in the space of the model and one name for what it is made of (`Material::name`). Nothing is united, and no triangles are made out of a hull.

**The unit.** All lengths are units of the plugin files, like the places of drawn vertices. The blocks of solid shapes have a unit of their own, and the reader multiplies every length in them by 7 (`solid::UNITS`): places, sizes, radii and points. That is claim C11 of [the spec](../../specs/nif/solid-shapes.md), a `[hypothesis]` that the request [nif-solid-unit](../../specs/observations/nif-solid-unit.md) puts to the player's files. One kind of mesh, `bhkNiTriStripsShape`, uses the block of drawn meshes for its points, and those stay as they are (C34, `[hypothesis]`). A place has one scale, that of the nodes. It is not in the lengths, so they still have to go through it.

**What is read, left out and refused.**

| Kind of block | What happens |
| --- | --- |
| `bhkCollisionObject` with `bhkRigidBody` or `bhkRigidBodyT` | Read. A plain body stands where its node stands, the other one has a place of its own |
| Boxes, balls, capsules, hulls | Read |
| Several balls in one block | Read. Each is a shape of its own |
| Lists, turned shapes, search trees | Read: the shapes in them. The tree itself is passed over |
| Packed meshes and meshes of strips | Read. Each piece of a packed mesh is a shape with its own material and filter |
| Joints: balls, hinges, slides, springs, ragdoll joints, chains, and those that break or give way | Read. A damaged one is named with `Why::Damaged`, and the bodies are there without it |
| Other kinds of joints, and those of a body that is not read | Left out: `Why::Joint` |
| The bodies of bones | Left out: `Why::Ragdoll` |
| Bodies that only notice what enters them | Left out: `Why::Region` |
| Cylinders, planes, and every kind that is not known | Left out: `Why::Unknown`. The rest of the model is there |
| Points in a shorter form that no page settles | Left out: `Why::Packed` |
| A shape that is mirrored, stretched or scaled to nothing, a body whose turn is none | Left out: `Why::Place`. A turn may be a hundredth off |
| A shape without a size, a point or a triangle | Left out: `Why::Empty` |
| A search tree with a scale | Its shape is read, and the tree is named: `Why::Scale` |
| A damaged block of a kind that is read, also with a number above a thousand million or a triangle in two pieces | The file is refused, with the block and the reason |

What moves by itself is there at rest: a controller on a node is named with `Why::Movement`, and its body stands where the file puts it.

What it reads rests on the claims C1 to C44 of the spec. 19 of them are hypotheses with thirteen observation requests: the unit, which way turns go, whether the thin skin of a box lies outside of it, which of several materials counts, and others.

`SolidModel::to_file` makes a file from shapes that were made in code. It is for tests: a hull is written without its planes and a mesh with an empty search tree, and nobody has tried such a file in the game.

## The bodies of bones

`joints::JointedBones::read` gives the bodies on the bones of a skeleton and what holds two of them together, with which a person or a creature falls down limp. A body has the name of its bone, its place at rest, its weight and the middle of it, its shapes, and how it slides, springs back and slows down. A joint names its two bones, the lower one first, and has for each the point, the line and the direction from which angles count, all in the space of the model at rest, and how far the two can turn: about one line, about a point within a lean, a plane and a twist, or every way. A joint that is damaged, or that names a body which is not read, is left out by name. `JointedBones::or_one_for_all` gives a skeleton without bodies one box around all of its bones, so that somebody who has it falls over in one piece. The simulation and the picture both ask for it, so that they have the same parts.

What it reads rests on [the spec of the joints](../../specs/nif/joints.md) and on the claims of the solid shapes. `JointedBones::to_file_with` writes made-up bodies onto the bones of a made-up figure, for tests.

## Limits

A damaged file is refused with the block and the reason: a tree that contains itself, a bone that is not in the tree, a weight for a bone or a vertex that is not there, a triangle without its corners, a key before the one in front of it, a curve that runs past its list. Every count is compared with what is left of the block before anything is made, and what a file leaves to the reader, such as the triangles of a strip, counts as well. All skins of a file together may take 64 MiB, and so may its animations, its solid shapes and the curves of its surfaces (`MAX_BYTES`). A curve of a surface beyond that is named and not read. A property has up to 64 controllers, and of two turning nodes above a part only the inner one goes with it, and the outer one is named. Solid shapes may stand in each other up to 32 deep, and a shape that contains itself is refused.

[fuzz](fuzz/README.md) holds the fuzz targets of these readers.

## Role

`domain`. It reads and writes the container and what is in it from and to bytes; no input or output.
