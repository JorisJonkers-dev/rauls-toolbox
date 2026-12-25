# nvsim-physics

What holds a body in the world: the ground, the walls and the steps. The answer is bit for bit the same on every system, because the machines of a session compare hashes and a replay compares exact bits.

Role: `domain`. No file, no clock, no process. The design is in [engine-extension.md](../../docs/design/engine-extension.md).

| File or folder | Holds |
| --- | --- |
| `src/cell.rs` | `CellKey`: a square of a worldspace, or a room of its own |
| `src/solids.rs` | `Contents`: what a cell has, the heights of its land and `Thing`s with a box. `Solids`: what is solid in it, made from that and from nothing else |
| `src/cache.rs` | `SolidsCache`: the solids that were made already |
| `src/mover.rs` | `step_body`: where a body is one tick later. `src/mover/near.rs` finds what it meets, and `src/mover/out.rs` the way out of what it is in |
| `src/rules.rs` | `Rules`: the numbers of a body |
| `src/around.rs` | `Around`: what this domain asks of the others. `Move`: the system `physics.move` |
| `src/stores/motion.rs` | How every body moves, with `throw`. The command and the event are in `src/commands/` and `src/events/` |
| `src/section.rs` | The section `physics` of a save, and `Motions` for the repair in a session |
| `tests/game/mod.rs` | A small game with this domain and no other: the pattern for an `Around` |

## How a body goes

A body is a post with a round end above and below. `step_body(body, wish, rules, seconds, solids)` is a pure function:

1. Whoever is in something is pushed out, out of the deepest thing first, 8 times at most. A push further than one unit leads to where the tick has not looked. So the way there and its end are looked at too, and the 6 shortest ways out are tried.
2. Who stood before stands on what is up to one step below him. So he goes down a stair and a hill without a fall.
3. A wish is a way as seen from above. The ground lifts it, so a slope makes nobody slower.
4. What is flat enough bends the way upwards. Everything else is a wall: the way goes on along the crease between it and the ground, or along the edge between two walls.
5. When that is shorter than the wish, the body tries it one step higher and comes down again. It stays there if it came further and stands.
6. Who jumps or has nothing under him flies: the pull makes him faster down to the greatest speed, and a wish changes his speed a little.
7. A fall ends on what is flat enough, or between steep things whose common way down is flat enough. On a steeper slope the body slides, and nothing steep lifts it.
8. A way is bent 6 times in a tick at most. What is left of it after that is not gone, so a tick always ends.
9. An eighth of a unit always stays between a body and a thing. All numbers are seen from the feet, so they are small wherever that is.
10. Who falls at the greatest speed and is under the land is put on it.

Where it ends, each with a test in `src/mover/tests.rs`:

| Case | What happens |
| --- | --- |
| A step | One tick is enough for a step of any height up to the limit, so whoever draws the body has to smooth it |
| A corner, or a gap that is too narrow | The body stands still in front of it and comes out the way it came |
| The edge of a ledge | It stands as long as the edge is under its round end, so its middle can be up to 14 units beside it |
| Between slopes that are all too steep | It stands, can jump, and can walk along the bottom, also up and down. Where the bottom is too steep as well it slides down |
| A wall that leans over | It falls past the upper edge as past an upright wall |
| A jump against a slope that is too steep | It gets as high as any jump and slides back, whether the body runs or presses on |
| It starts inside something, or something appears around it | It comes out on the nearest side that has room and to which no wall bars the way, out of the ground always upwards. Where there is none it stays, and it can walk out. No way out is longer than a cell |
| A very fast fall | It meets even a floor without any thickness |
| A thing with a number that is none, a box inside out, or a turn without a length | It is not solid |
| Two cells whose heights at their border differ, as when a plugin changes only one | There is a gap without a wall, as in the picture. For who comes from the lower side it is a step, or else a wall up to his own height. When it is higher still he comes under the ground, falls for five seconds and is put on it |

## What is solid

- **The ground** is what is drawn: the same two triangles for every square as in `nvengine-render`, and the points on the border of two cells have the same bits in both. A test holds the first squares fast. How the game cuts them is open.
- **A thing** is its box, turned as the thing is, until the shapes inside models are read. So the opening of a door frame is closed as well.
- **Late is allowed, different is not.** `Solids` name the contents that they were made from. The tick asks for the solids of the contents of this tick, and makes them itself when nobody did. So whoever runs the game can call `SolidsCache::warm` from another thread, or not. `SolidsCache::late` counts how often a tick had to make some. What nobody asked for in 600 ticks goes, so what is made too early is made twice.

## In a game

`Around` answers who has a body, where it is, what it wants, what is in a cell, and takes the new place. [`nvsim-game`](../nvsim-game/README.md) answers from the stores of the other domains. The system runs after every system that writes what `Around::access` names.

- `stores::motion::MOTION` has the speed of each body, as it really was in the tick, and whether something holds it. A body that comes to rest is no change any more, so nobody is told of it.
- A script, a code mod and an explosion throw a body with `stores::motion::throw`, and from outside the command `throw` does it, with the permission `physics.write`. The event `thrown` says so. Whoever puts a body somewhere else does that in the domain that owns places, and it keeps its speed.
- A guest of a session works out beforehand where his body will be with `SolidsCache::around` and `step_body`. It is what the host gets, bit for bit, as long as the wish and the things around are the same.

## The numbers are guesses

No public page gives them, so each is a choice of ours and a `[hypothesis]`, in one place: `Rules::default`. A length is in units of a plugin file, of which 70 are a metre (`[documented]`, claim C3 of [placed-reference](../../specs/records/placed-reference.md)).

| Number | Here | Waits for this observation, not requested yet |
| --- | --- | --- |
| `height`, `radius` | 128 and 18: 1.83 m high, half a metre wide | The lowest passage and the narrowest gap between two boxes that the player gets through |
| `speed` | 350 in a second, 5 m | The time for a way of 7,000 units, on flat ground and up a slope. The game has more speeds than one |
| `jump`, `pull` | 70 high, with the pull of the Earth | The greatest height of a jump, and the time until he stands again |
| `fastest` | 3,500 in a second, 50 m | The time for a fall of 20,000 units |
| `step` | 28, 40 cm | The highest box onto which he walks |
| `slope` | 1.2 up for 1 forward, 50 degrees | The steepest ramp on which he comes up, and the one on which he starts to slide |
| `steering` | 700 in a second | How far a jump goes when he turns round in the air |

That a body is a post with round ends, slides down where it is too steep and keeps its speed on a slope is a `[hypothesis]` as well. The same ramps and boxes answer it.

## What it costs

`cargo bench -p nvsim-physics --bench bodies` measures it with 50 people in one cell with hills and 400 boxes that stand askew. The middle of all ticks, in three runs on one x86-64 desktop with 16 threads that was busy with other programs (a load of 10 to 26):

| What | Time |
| --- | --- |
| A tick in which 50 people walk and now and then jump | 0.6 ms, about 12 µs for each. A tick may take 16.7 ms |
| A tick in which 50 people stand | 0.2 ms |
| Making the solids of a cell with 400 boxes | 0.09 ms |

One tick in a hundred with people who walk took longer than 1.2 ms at a load of 10 and than 4.5 ms at 25, where the slowest took 8.9 ms. It was not measured on a machine that does nothing else. The boxes of a cell are in a tree, so a body looks only at those near it. How the time goes up with more boxes was not measured either.

## What is missing

- **Bodies do not push or block each other.** They go through one another.
- A thing that reaches further than one cell from its own cell is not met there.
- A tick is a sixtieth of a second, the rate with which every game starts. A system is not told the rate of a save.
- Nothing carries a body along: neither a lift nor a turning thing. It pushes him out of its way.
- Beyond 262,144 units from the middle of a world a position has steps of 1/32, and bodies start to tremble.
- There is no swimming, crawling, climbing or flying, and a fall hurts nobody.

## The library

Questions about space go to [`parry3d`](https://docs.rs/parry3d) 0.31.1, under the Apache licence 2.0, which `deny.toml` allows. It is the geometry of the physics library Rapier without its moving bodies. With it come 13 packages that the root workspace did not have, all under licences that `deny.toml` allows.

It is built without its standard features. These three are on:

| Feature | Gives |
| --- | --- |
| `required-features` | Three dimensions and numbers of 32 bits, which the library cannot do without |
| `alloc` | The shapes that hold a list, such as a mesh and a tree of boxes |
| `enhanced-determinism` | The sine and its like from the library `libm` and not from the system, no vector instructions in the maths library `glam`, and tables that keep their order |

`simd8` has to stay off: it changes how many numbers are added at once, and with that the last bits. The library does not compile with it and `enhanced-determinism` together (`src/lib.rs` of 0.31.1).

What its answers cannot be used for here. The way of a body is found in `src/mover/near.rs` instead, from the nearest points of a line and a side, which are calculated and not searched for:

| Function | What is wrong with it for a body that has to stand still |
| --- | --- |
| `cast_shapes`: the first thing that a moving shape meets | The place is up to 0.14 units off and the direction of the side up to 0.08. It once met something that is not on the way. The test `the_search_of_the_library_is_too_far_off_for_a_body_that_stands` holds it, and fails when the library gets better |
| `closest_points` of a line and a triangle or a box | The distance is good, but the point was up to 0.8 units beside the nearest one. Measured once, and no test holds it |

## The same on every system

The documentation of the library names the feature and promises nothing for the library alone. The [promise](https://rapier.rs/docs/user_guides/rust/determinism) is that of Rapier: the same on every machine that keeps to IEEE 754-2008, with this feature and without `simd8`. So the crate measures it. `tests/equal_results.rs` asks 10,000 questions that a seed decides and has one hash of the exact bits of all answers: the first thing on a line, the first thing that a moving person meets, distances, nearest points, how deep a person is in something, and what a tree of boxes finds. Every field of an answer counts. Among them are the nasty ones: touching, along a face, along an edge, at a corner, a triangle without an area, a person who starts inside something or does not move, and places 131,072 units from the middle of the world, where a number has steps of 1/64. Two kinds ask what a person needs in every tick, starting exactly where he touches: on or beside one thing, and in the corner of a floor and a wall, along, against and away from it.

The merge queue runs the test on Linux, on macOS and on Windows. When a hash differs, the message names the kind of question. On one x86-64 machine the hash was the same without optimisation, with it, with every vector instruction that the processor has, and for the program for Windows under Wine. Without `enhanced-determinism` it is the same in a plain program and another one as soon as the program may use the newer instructions (AVX2 and FMA). So a second test looks whether the switch is on.

An answer with something in it that is no number counts as such and not by its bits, because processors write that differently. There is none in the 10,000.
