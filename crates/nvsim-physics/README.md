# nvsim-physics

What holds a body in the world: the ground, the walls and the steps. The answer is bit for bit the same on every system, because the machines of a session compare hashes and a replay compares exact bits.

Role: `domain`. No file, no clock, no process. The design is in [engine-extension.md](../../docs/design/engine-extension.md).

So far the crate holds the proof on which the rest is built, and nothing else.

## The library

Questions about space go to [`parry3d`](https://docs.rs/parry3d) 0.31.1, under the Apache licence 2.0, which `deny.toml` allows. It is the geometry of the physics library Rapier without its moving bodies. With it come 13 packages that the root workspace did not have, all under licences that `deny.toml` allows.

It is built without its standard features. These three are on:

| Feature | Gives |
| --- | --- |
| `required-features` | Three dimensions and numbers of 32 bits, which the library cannot do without |
| `alloc` | The shapes that hold a list, such as a mesh and a tree of boxes |
| `enhanced-determinism` | The sine and its like from the library `libm` and not from the system, no vector instructions in the maths library `glam`, and tables that keep their order |

`simd8` has to stay off: it changes how many numbers are added at once, and with that the last bits. The library does not compile with it and `enhanced-determinism` together (`src/lib.rs` of 0.31.1).

## The same on every system

The documentation of the library names the feature and promises nothing for the library alone. The [promise](https://rapier.rs/docs/user_guides/rust/determinism) is that of Rapier: the same on every machine that keeps to IEEE 754-2008, with this feature and without `simd8`. So the crate measures it. `tests/equal_results.rs` asks 10,000 questions that a seed decides and has one hash of the exact bits of all answers: the first thing on a line, the first thing that a moving person meets, distances, nearest points, how deep a person is in something, and what a tree of boxes finds. Every field of an answer counts. Among them are the nasty ones: touching, along a face, along an edge, at a corner, a triangle without an area, a person who starts inside something or does not move, and places 131,072 units from the middle of the world, where a number has steps of 1/64. Two kinds ask what a person needs in every tick, starting exactly where he touches: on or beside one thing, and in the corner of a floor and a wall, along, against and away from it.

The merge queue runs the test on Linux, on macOS and on Windows. When a hash differs, the message names the kind of question. On one x86-64 machine the hash was the same without optimisation, with it, with every vector instruction that the processor has, and for the program for Windows under Wine. Without `enhanced-determinism` it is the same in a plain program and another one as soon as the program may use the newer instructions (AVX2 and FMA). So a second test looks whether the switch is on.

An answer with something in it that is no number counts as such and not by its bits, because processors write that differently. There is none in the 10,000.
