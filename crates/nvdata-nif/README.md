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

`model::Model::read` gives what can be drawn of a model without knowing how it moves: its parts, each with its place in the model, its vertices and triangles, the paths of its textures, and what its alpha does. `Model::to_file` makes a file from parts that were made in code, for tests and examples.

What the reader does not know is never guessed. It is left out and named in `Model::left_out` with its block and the reason: shapes that a skeleton moves, particles and every other type of block that is not known, hidden parts, movement, the bodies of the physics, and properties. A part whose movement or property is left out is there without it.

A file can come from any mod, so nothing about it is trusted. Refused are links to blocks that are not there or of another type, a tree that has a block twice (it could be a circle), numbers that are not finite, triangles without their vertices, and more than 8,192 parts, 2,097,152 vertices or 4,194,304 triangles in one model.

What it reads that way rests on these claims. The rows are those of [notices/lodwright-rs/provenance](../../notices/lodwright-rs/provenance).

| Claim | Says | Tag and source |
| --- | --- | --- |
| M1 | Bit 0 of the flags of a node or a shape hides it with all that is below it. | `[hypothesis]` |
| M2 | `BSFadeNode`, `BSMultiBoundNode`, `BSOrderedNode` and `BSValueNode` are kinds of `NiNode`, so they begin with its fields. | `[documented]`: [PyFFI, NiNode](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiNode-class.html), read 2026-12-25. That they do nothing but group is a `[hypothesis]`. |
| M3 | `BSSegmentedTriShape` is a kind of `NiTriShape`. | `[documented]`: [PyFFI, BSSegmentedTriShape](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.BSSegmentedTriShape-class.html), read 2026-12-25 |
| M4 | The nine numbers of a rotation are three rows, and a turned coordinate is a row times the vector. | `[observed]` for the shapes of LOD models: row `game-object-shape-offset`. That the places of the nodes above a shape count too is a `[hypothesis]`. |
| M5 | A set of textures has six slots: the colours, the directions with the gloss, the glow, the height, the environment and its mask. `Lighting30ShaderProperty` is a kind of `BSShaderPPLightingProperty`. | `[documented]`: [PyFFI, BSShaderTextureSet](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.BSShaderTextureSet-class.html) and [BSShaderPPLightingProperty](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.BSShaderPPLightingProperty-class.html), read 2026-12-25. Where the set is named: row `game-lod-object-block-nif`. |
| M6 | Bit 5 of the second shader flags stands for the colours of the vertices. | `[documented]`: row `nif-no-lighting-property-layout`. That they do not count without it is a `[hypothesis]`. |
| M7 | The front of a triangle is where its corners go round counter-clockwise. Bits 10 and 11 of the flags of `NiStencilProperty` say which sides are drawn, and 3 means both. | `[documented]` for the library: [PyFFI, NiStencilProperty](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiStencilProperty-class.html) and [MWSE, niStencilProperty](https://mwse.github.io/MWSE/types/niStencilProperty/), read 2026-12-25. For this game it is a `[hypothesis]`. |
| M8 | Bit 0 of the flags of `NiAlphaProperty` mixes a part with what is behind it, bit 9 tests its alpha, and bits 10 to 12 say how: from 0 on always, less, equal, less or equal, greater, not equal, greater or equal, never. | `[documented]`: row `nif-alpha-flags` for the bits; [PyFFI, NiAlphaProperty](https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat.NiAlphaProperty-class.html), read 2026-12-25, for the comparisons |

## A model that moves

`figure::Figure::read` gives the same parts with the tree of nodes that they hang from, and the skin of each part that bones move. A skeleton is a figure without parts. Places are not multiplied out: a node stands in the space of the one above it, and `Figure::places` works out where all of them are in a pose. A skin has its bones with their weights and their way back to the pose in which the part was bound, and its partitions with their body parts. `Skin::influences` gives the bones of each vertex, whichever of the two places in the file has the weights.

What it reads rests on the claims C1 to C13 of [the spec](../../specs/nif/skins-and-animations.md).

## Animations

`motion::Motion::read` gives the sequences of a file: an animation file has one as a rule, and a model may have several. A sequence has its times, its text keys and a track for each thing that it moves, found by the names of the node, the property and the controller. A track holds the keys as the file has them, of every kind, or a spline with its points still packed. An interpolator of a kind that is not known leaves its track without a movement and is named in `Motion::left_out`, and so are the notes of a sequence.

`Track::at` gives the value of a track at a time. What it promises:

- **The same track and time give the same bits on every system.** It uses only what every processor does alike: addition, subtraction, multiplication, division and its rest, rounding and the square root, in 64 bits, with one rounding to 32 bits at the end. Its sine and its arc tangent are its own (`src/motion/maths.rs`). Tests hold the bits.
- **It has no state**, so times may come in any order, and two tracks never disturb each other.
- **A track with a movement has an answer for every time.** Before the first key it is the value of the first, after the last key that of the last. For a track that was read, every number of it is finite, and a turn has length 1: the reader refuses numbers above a thousand million (`LARGEST`).
- **What the file does not say is not made up.** A track that has only a turn gives no move and no scale, and `Pose::over` keeps those of the node.

Which kind of key gives which curve is in the claims C22 to C37 of the spec. The curves are the usual ones of their names. How the game puts them together is a hypothesis in eight places, each with an observation request: which tangent is which, uneven times, the way of a turn, the order of three angles and others.

How a sequence repeats, how fast it runs and how several are mixed is the business of whoever plays it. `Sequence` only says what the file asks for.

## Limits

A damaged file is refused with the block and the reason: a tree that contains itself, a bone that is not in the tree, a weight for a bone or a vertex that is not there, a triangle without its corners, a key before the one in front of it, a curve that runs past its list. Every count is compared with what is left of the block before anything is made, and what a file leaves to the reader, such as the triangles of a strip, counts as well. All skins of a file together may take 64 MiB, and so may its animations (`MAX_BYTES`).

[fuzz](fuzz/README.md) holds the fuzz targets of these readers.

## Role

`domain`. It reads and writes the container and what is in it from and to bytes; no input or output.
