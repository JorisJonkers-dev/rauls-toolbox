# nvsim-physics

What holds a body in the world: the ground, the walls and the steps. The answer is bit for bit the same on every system, because the machines of a session compare hashes and a replay compares exact bits.

Role: `domain`. No file, no clock, no process. The design is in [engine-extension.md](../../docs/design/engine-extension.md).

| File or folder | Holds |
| --- | --- |
| `src/cell.rs` | `CellKey`: a square of a worldspace, or a room of its own |
| `src/solids.rs` | `Contents`: what a cell has, the heights of its land and `Thing`s. `Solids`: what is solid in it, made from that and from nothing else |
| `src/solids/shapes.rs` | `Shapes`: what is solid of a model, made from what [`nvdata-nif`](../nvdata-nif/README.md) read of it, with a list of what is left out |
| `src/solids/piece.rs` | `Piece`: one shape without a hollow, as a body meets it. The only place where the mover meets the kinds of shapes |
| `src/solids/hull.rs` | `Hull`: the smallest such shape around some points |
| `src/solids/sight.rs` | `Sight`: how far one sees from a place in every direction. No rule asks it, only whoever draws |
| `src/cache.rs` | `SolidsCache`: the solids that were made already |
| `src/mover.rs` | `step_body`: where a body is one tick later. `src/mover/near.rs` finds what it meets, and `src/mover/out.rs` the way out of what it is in |
| `src/rules.rs` | `Rules`: the numbers of a body |
| `src/around.rs` | `Around`: what this domain asks of the others. `Move`: the system `physics.move` |
| `src/stores/motion.rs` | How every body moves, with `throw`. The command and the event are in `src/commands/` and `src/events/` |
| `src/limp/` | Bodies that fall down limp. `Limbs`: the parts and the joints, made from the skeleton file. `Fallen`: where the parts are. `fall_on`: where they are one tick later. `Fall`: the system `physics.fall` |
| `src/stores/fallen.rs` | Who has fallen, with `fall`. The command `fall` and the events `fell`, `rests` and `stays` are beside those of the other store |
| `src/section.rs` | The section `physics` of a save, and `Motions` for the repair in a session |
| `tests/game/mod.rs` | A small game with this domain and no other: the pattern for an `Around` |

## How a body goes

A body is a post with a round end above and below. `step_body(body, wish, rules, seconds, solids)` is a pure function:

1. Whoever is in something is pushed out, out of the deepest thing first, 8 times at most. A push further than one unit leads to where the tick has not looked. So the way there and its end are looked at too. When that way is barred, the next one is tried that goes at least 45 degrees another way.
2. Who stood before stands on what is up to one step below him. So he goes down a stair and a hill without a fall.
3. A wish is a way as seen from above. The ground lifts it, so a slope makes nobody slower.
4. What is flat enough bends the way upwards. Everything else is a wall: the way goes on along the crease between it and the ground, or along the edge between two walls.
5. When that is shorter than the wish, the body tries it one step higher and comes down again. It stays there if it came further and stands.
6. Who jumps or has nothing under him flies: the pull makes him faster down to the greatest speed, and a wish changes his speed a little.
7. A fall ends on what is flat enough, or between steep things whose common way down is flat enough. On a steeper slope the body slides, and nothing steep lifts it.
8. A way is bent 6 times in a tick at most. What is left of it after that is not gone, so a tick always ends.
9. An eighth of a unit always stays between a body and a thing. All numbers are seen from the feet, so they are small wherever that is.
10. Who falls at the greatest speed and is under the land is put on it.

Where it ends, each with a test in `src/mover/tests.rs` or `src/mover/among_shapes.rs`:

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
| It starts in a triangle of a mesh | It comes out on the side where most of it is already, and out of one that is nearly flat straight up or down |
| It starts in the middle of a room of triangles | It is in nothing, and the walls hold it from inside |
| A round thing that is lower than a step, such as a ball | It is a wall all the same. One tick further on the body would come down where the ball is too steep |
| A gap in a floor that is narrower than the body | It sinks in as far as its round end does, and walks on |
| The edge of an upright plate, met exactly in its plane | It is a wall like any other |
| A thing with a number that is none, a box inside out, or a turn without a length | It is not solid |
| A thing with a size that is none, that is 1/1024 or less, or with which its shapes would reach further than 524,288 units | It is not solid. What a model has beyond that by itself is left out before, whatever the size |
| Two cells whose heights at their border differ, as when a plugin changes only one | There is a gap without a wall, as in the picture. For who comes from the lower side it is a step, or else a wall up to his own height. When it is higher still he comes under the ground, falls for five seconds and is put on it. On the border itself the higher of the two counts, whichever comes first in a list |

## How a body falls limp

Whoever dies, or is let go by a key or a mod, is no post any more but the parts of the skeleton file. Why all of it is state, which papers the way is from and what the owner can change is in [bodies-that-fall](../../docs/design/bodies-that-fall.md); what stands in the file is in [the spec of the joints](../../specs/nif/joints.md). `limp::fall_on(fallen, limbs, rules, seconds, solids)` is a pure function like `step_body`:

1. A push that waits is given to the parts, half to the nearest one and half to all, and wakes a body that lies.
2. The tick is cut into 5 to 24 steps, more of them the harder something hits. In each one the parts go on, the joints bring them back from the first one to the last, what is in something comes out of it with friction, and the joints come once more from the last one to the first. While the ends of a joint are still more than a quarter of a unit apart, that is done again, at most eight times. What puts a part right gives it speed only out of the energy that the joints and the ground took from the body in the same step.
3. A body that has been calm for 20 ticks, after a second on the ground, lies. The longer something holds it, the more counts as calm, so everybody comes to rest and nobody is stopped in the middle of a movement. Its places are rounded, its speeds are zero, and it is not worked out any more. Once in 60 ticks the system asks whether something still holds it.

| Case | What happens |
| --- | --- |
| The skeleton has no body at all | One box around all bones falls over in one piece (`JointedBones::or_one_for_all` of `nvdata-nif`). It gets the start of a turn, because it would stand like a chair |
| No body of the skeleton has a weight | Nothing can move it, so nobody falls: the event `stays` says so |
| The body does not stand but sits or lies | Whoever answers `Around::limp` says in `Limp::on` on what, and with a `Posture` where the bones are. The parts begin there. That thing lets them go no deeper and never pushes them out (`Fallen::off`) |
| Nobody can read the skeleton | The person stays as they stand. They are looked at once and cost nothing from then on |
| The skeleton is another one than when the body fell, because a mod has changed | The body stays where it is |
| No joint holds a body to the others, or the reader has left one out | The parts that hang together fall, and the bone of the other one goes with the bone above it |
| The body begins with its head in a wall, because it is longer than the post that it was | All of it is put back to the side on which it stood. Where there is no room for that, what is in the wall comes out slowly |
| A body in the file has no shape, or one that nobody can read | It is a small ball |
| It lies on something that goes away | It falls on within a second |
| It falls through a hole in the world | At a height of -65,536 it is out of every world, and lies |

## What is solid

- **The ground** is what is drawn: the same two triangles for every square as in `nvengine-render`, and the points on the border of two cells have the same bits in both. A test holds the first squares fast. How the game cuts them is open.
- **A thing** is as solid as the shapes inside its model: `Thing::shapes`, turned as the thing is and as many times as large. A thing whose model has none, or none that can be used, is the box around what is drawn.
- **The shapes of a model** are made once, with `Shapes::of`, and all things with the model share them. So the memory and the work grow with the number of models and not with that of things. The solids of a cell stay a function of its contents alone.
  Whoever hands in a thing before its model is read, and so with its box, gets another answer than a machine that has read it. So a game reads the models of a cell before anybody can walk in it.
- **The size of a thing** multiplies its shapes, their skins and its box, along all axes alike and around the place where it stands (`[hypothesis]`, claim C16 of [placed-reference](../../specs/records/placed-reference.md)). It is worked out for the pieces that a body is near, so things of any size share the shapes of one model. A test compares 2,000 shapes, in five sizes and turned any way, with models that have all their numbers so many times as large. A point of a hull keeps to the grid of its model, so in a thing three times as large it can be three thousandths of a unit off. Whether a triangle or a side of a hull is too narrow to count goes by the model too. That is less than 1/128 of a unit, so even in a thing 1000 times as large nobody fits through the gap. What the size 1 gives is what a thing without a size gave, bit for bit.
- **A mesh** is solid from both sides and has no inside: every triangle is a plate. Which side the file calls the front does not count.
- **The skin** of a shape lies around it (`[hypothesis]`, claim C14 of [solid-shapes](../../specs/nif/solid-shapes.md)). A box with a skin keeps sharp corners, which at the usual skin is a quarter of a unit too much there. A hull, a ball, a capsule and a triangle are round where the skin is.
- **Late is allowed, different is not.** `Solids` name the contents that they were made from. The tick asks for the solids of the contents of this tick, and makes them itself when nobody did. So whoever runs the game can call `SolidsCache::warm` from another thread, or not. `SolidsCache::late` counts how often a tick had to make some. What nobody asked for in 600 ticks goes. `SolidsCache::keeps` says whether something is there and counts as asking, so what was made beforehand stays until a body comes.

### What is not solid

`Shapes::left_out` says it by the name of the node, the number of the body and of the shape, and why. The rest of the model stays solid. No case stops the program or gives a place that is no number: a test lets bodies run through worlds of such things.

| What the file says | Why it is left out |
| --- | --- |
| A number that is none or infinite, in what the shape needs or in its place | `NoNumber` |
| Something further than 524,288 units from the middle of the model, twice as far as a world reaches | `TooFar` |
| A shape without a size, or with one below zero. A box may be flat | `NoSize` |
| A hull without three points that are not on one line. When all are in one plane, it is a plate | `TooFewPoints` |
| A hull with more than 1,024 points, because the time for it grows with the square of their number | `TooManyPoints` |
| A triangle that is less wide than a 128th of a unit. Only it is left out, with how many there are of its kind | `NoArea` |
| A triangle with a corner that the mesh does not have, as before | `NoCorner` |
| A mesh with which the model comes over 131,072 triangles, or over as many points of meshes. A hull with which the squares of the points of its hulls come over 2,097,152: two hulls with 1,024 points, or 512 with 64 | `TooMuch` |
| Every shape after the first 16,384. One line says it for all of them | `TooManyShapes` |

The last two and the points of a hull are counted before anything is made of a shape, in the order of the file. The numbers are choices, meant to be far beyond what anybody makes for a game. So a file that is damaged or made to do harm does not hold up the tick that has to make its shapes, and every machine leaves out the same. A shape that is too much takes nothing, so a smaller one after it still has room. One that is left out for another reason has taken its part.

### Which kind meets which

It is open (question B4, claim C7). So every shape of a thing that rests is solid for every body: also one in a layer for water or for triggers, one that the file calls not active, and one below a node that is not drawn (`[hypothesis]`, claims C1, C31 and C38). `Shapes::kinds` passes on what the file says. The answer belongs in `Shapes::near`, which picks the pieces that a body can meet: it is the one place where a kind would be passed over.

## In a game

`Around` answers who has a body, where it is, what it wants, what is in a cell and how long a tick is, and takes the new place. The rate belongs to the save. So a game that lets a save have its own has to answer `Around::seconds` with it: without an answer a tick is a sixtieth of a second, the rate with which every game starts. [`nvsim-game`](../nvsim-game/README.md) answers from the stores of the other domains. The system runs after every system that writes what `Around::access` names.

- `Solids::top_of_things` says how high the highest thing is over a place on the map. Whoever draws rain asks it, and no rule of the simulation does.
- `stores::motion::MOTION` has the speed of each body, as it really was in the tick, and whether something holds it. A body that comes to rest is no change any more, so nobody is told of it.
- A script, a code mod and an explosion throw a body with `stores::motion::throw`, and from outside the command `throw` does it, with the permission `physics.write`. The event `thrown` says so. Whoever puts a body somewhere else does that in the domain that owns places, and it keeps its speed.
- A guest of a session works out beforehand where his body will be with `SolidsCache::around` and `step_body`. It is what the host gets, bit for bit, as long as the wish and the things around are the same.

## The numbers are guesses

No public page that was read gives them, so each is a choice of ours and a `[hypothesis]`, in one place: `Rules::default`. A length is in units of a plugin file, of which 70 are a metre (`[documented]`, claim C3 of [placed-reference](../../specs/records/placed-reference.md)).

| Number | Here | Waits for this observation, not requested yet |
| --- | --- | --- |
| `height`, `radius` | 128 and 18: 1.83 m high, half a metre wide | The lowest passage and the narrowest gap between two boxes that the player gets through |
| `speed` | 350 in a second, 5 m | The time for a way of 7,000 units, on flat ground and up a slope. The game has more speeds than one |
| `jump`, `pull` | 70 high, with the pull of the Earth | The greatest height of a jump, and the time until he stands again |
| `fastest` | 3,500 in a second, 50 m | The time for a fall of 20,000 units |
| `step` | 28, 40 cm | The highest box onto which he walks |
| `slope` | 1.2 up for 1 forward, 50 degrees | The steepest ramp on which he comes up, and the one on which he starts to slide |
| `steering` | 700 in a second | How far a jump goes when he turns round in the air |
| `pushes` | 1: a limp body gets the push of what hit it and nothing more | How far somebody goes whom a weapon kills. It is requested: [push-of-a-death](../../specs/observations/push-of-a-death.md) |

That a body is a post with round ends, slides down where it is too steep and keeps its speed on a slope is a `[hypothesis]` as well. The same ramps and boxes answer it.

## What it costs

`cargo bench -p nvsim-physics --bench bodies` measures it with 50 people in one cell with hills and 400 things that stand askew, about 80 by 120 by 100 units each. The things of a cell share 40 models. The middle of all ticks, and what 99 of 100 ticks stay below, as the range of three runs on one x86-64 desktop with 16 threads that was busy with other programs (a load of 6 to 8):

| The 400 things | 50 people walk and now and then jump: middle | 99 of 100 | They stand: middle |
| --- | --- | --- | --- |
| Boxes | 0.33 to 0.44 ms | 0.43 to 1.30 ms | 0.09 to 0.13 ms |
| Meshes of 200 triangles | 1.21 to 1.26 ms | 1.90 to 2.25 ms | 0.36 to 0.37 ms |
| Hulls of 22 points | 0.37 to 0.41 ms | 0.47 to 0.59 ms | 0.11 ms |
| Hulls of 110 points | 0.77 to 0.92 ms | 1.33 to 1.49 ms | 0.17 to 0.23 ms |

A tick may take 16.7 ms. The [plan](../../docs/design/first-playable.md) gives this crate 2 ms in 99 of 100 ticks, and among nothing but meshes it needed more in two of the three runs. The slowest tick of these runs took 4.0 ms. In an earlier run, at a load of 11, one took 13.3 ms.

`cargo bench -p nvsim-physics --bench falls` measures who falls limp: a person of 18 parts, over the first two seconds of the fall, 15 rounds, while nothing else was built on the same desktop. The best and the middle round, and the slowest tick of all:

| People who fall at once | Boxes on hills: best, middle | Slowest tick | Stairs: best, middle | Slowest tick |
| --- | --- | --- | --- | --- |
| 1 | 0.059 ms, 0.060 ms | 0.19 ms | 0.050 ms, 0.050 ms | 0.16 ms |
| 5 | 0.30 ms, 0.30 ms | 0.73 ms | 0.24 ms, 0.24 ms | 0.72 ms |
| 10 | 0.60 ms, 0.61 ms | 1.2 ms | 0.49 ms, 0.49 ms | 1.4 ms |
| 20 | 1.24 ms, 1.24 ms | 2.3 ms | 0.97 ms, 0.97 ms | 2.9 ms |

A hundred who lie cost 0.003 ms together. The slowest ticks are those of a hard hit, because they are cut into the most steps.

| What is made beside the tick | Time |
| --- | --- |
| The solids of a cell with 400 things, whatever their shapes are | 0.06 to 0.10 ms |
| The shapes of a model with 200 triangles | 0.04 to 0.05 ms |
| The shapes of a model with a hull of 22 points | 0.02 ms |
| The shapes of a model with a hull of 110 points | 0.18 to 0.19 ms |
| The most hulls of one model: two with 1,024 points, around a ball, or on a twisted curve, the worst that was found | 50 ms, 154 ms |
| The most triangles of one model, 131,072: side by side, or ever nearer to one point, the worst that was found | 39 ms, 300 ms |
| The most shapes of one model: 16,384 balls | 4 ms |

The last three rows were measured once and not by the bench, at a load of 14. So the worst model that is accepted takes less than half a second. Without a limit a model of 500 hulls with 1,024 points would take 37 s. Now two of them are solid, after 49 ms.

It was not measured on a machine that does nothing else. The things of a cell are in a tree and so are the triangles and shapes of a model, so a body looks only at those near it. Nobody measured how the time goes up with more things or triangles, except for the worst case: beside 131,072 triangles that are all in one place, a tick takes 121 to 295 ms for one body, every time.

## What is missing

- **Bodies do not push or block each other.** They go through one another, and so do people and those who lie.
- A limp body has no hold on things: it pushes nothing away, and a door closes through it.
- A thing that reaches further than one cell from its own cell is not met there.
- A body is as large as `Rules` say, whoever it is. A person and a creature have a size too, which nobody hands in.
- A thing that moves takes its shapes with it, but its cell is made anew in every tick in which it does.
- Nothing carries a body along: neither a lift nor a turning thing. It pushes him out of its way.
- Beyond 262,144 units from the middle of a world a position has steps of 1/32, and bodies start to tremble.
- Nothing limits how many triangles a body can touch at once. A model made to do harm can have 131,072 of them in one place, and slows down every tick of whoever stands there.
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
| `ConvexPolyhedron::from_convex_hull` | Of points on a coarse grid it now and then leaves one far outside: up to 90 units in 2,000 tries. The test `the_hull_of_the_library_leaves_points_far_outside` holds it. So `src/solids/hull.rs` makes the hull, on a grid of 1,024 steps for each unit, where the answer is exact |

## The same on every system

The documentation of the library names the feature and promises nothing for the library alone. The [promise](https://rapier.rs/docs/user_guides/rust/determinism) is that of Rapier: the same on every machine that keeps to IEEE 754-2008, with this feature and without `simd8`. So the crate measures it. `tests/equal_results.rs` asks 10,000 questions that a seed decides and has one hash of the exact bits of all answers: the first thing on a line, the first thing that a moving person meets, distances, nearest points, how deep a person is in something, and what a tree of boxes finds. Every field of an answer counts. Among them are the nasty ones: touching, along a face, along an edge, at a corner, a triangle without an area, a person who starts inside something or does not move, and places 131,072 units from the middle of the world, where a number has steps of 1/64. Two kinds ask what a person needs in every tick, starting exactly where he touches: on or beside one thing, and in the corner of a floor and a wall, along, against and away from it.

The merge queue runs both on Linux, on macOS and on Windows. When a hash differs, the message names the kind of question. On one x86-64 machine the hash was the same without optimisation, with it, with every vector instruction that the processor has, and for the program for Windows under Wine. Without `enhanced-determinism` it is the same in a plain program and another one as soon as the program may use the newer instructions (AVX2 and FMA). So a second test looks whether the switch is on.

`a_walk_among_shapes_has_one_hash_on_every_system` does the same for this crate. For each kind of shape 16 bodies walk and jump for 300 ticks between 198 things that stand askew, over a floor of 2,048 triangles, half of them in the middle of the world and half at its end. Every place and every speed counts. `a_walk_among_grown_things_has_one_hash_on_every_system` does it once more among things of four other sizes.

An answer with something in it that is no number counts as such and not by its bits, because processors write that differently. There is none in the 10,000.
