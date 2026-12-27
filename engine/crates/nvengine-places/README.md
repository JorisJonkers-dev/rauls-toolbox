# nvengine-places

What a place consists of beside things, people and the ground, on its way into the picture: light, water, plants, the far land, marks and emitters. It draws nothing and knows no renderer.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md), which says which group of work builds which kind.

Each kind has a folder of its own, so that several can be built side by side without a file that all of them change. These are there:

| Kind | Writes |
| --- | --- |
| [`emitters`](#fire-and-smoke) | `emitters` and `time` of the place |
| [`far`](#the-far-land) | `far_land`, `far_things`, `far_trees` and `near` of the place |
| [`light`](#the-light) | `light`, `fog` and `lamps` of the place |

## One kind of thing

A kind is a folder below `src/`, such as `src/water/`, and the build finds it. Its `mod.rs` has the function

```rust
pub fn register(app: &mut App)
```

which adds the systems of the kind. They run after the stage `Mirror` and before `Present`, as those of [nvengine-sky](../nvengine-sky) do. They read rows of the simulation, and write their own field of [`Place`](../nvengine-render#the-place) and no other one. What is too far away they leave out.

The rows are those of [nvsim-scenery](../../../crates/nvsim-scenery), [nvsim-world](../../../crates/nvsim-world) and [nvsim-light](../../../crates/nvsim-light), and of the crate `nvsim-weather` that the design plans. A rule of the game belongs there and not here.

`cargo fmt` does not find these folders, because only made code names them: `rustfmt --edition 2024 <file>` does it.

## Fire and smoke

`src/emitters/` says which of the things around the camera give particles. Every thing of the scene whose model has a system of particles becomes an emitter with the id of the thing. So does every addon node in a model, with the model and the limit of the record that has its number. All nodes with one number share the limit evenly.

**The seed** is made from the id of the thing, so two fires are not alike and one fire is the same on every machine. **The age** hangs on `time` of the place, which goes with the steps of the game and rests while it does. What was placed or switched on while the game ran began then. All else has always burned: `[hypothesis]`.

The emitters are those of the things of the last frame. So they are there exactly when their model is seen, and what moves is one frame late. A thing that is gone, switched off or too far away has none, and when it comes back it goes on as if it had never been away.

## The far land

`src/far/` follows the camera through the files of far land that a game has. Nothing of it is drawn yet. The head of [`mod.rs`](src/far/mod.rs) says what whoever draws can count on.

**Which block.** `View::choose` is a function of plain values: the cell of the camera, the near cells, how far the player wants to see, and the blocks that are there. It gives a list in one order on every machine. Land is finer the nearer it is. The block of a square gives way to the four finer ones when the square is near enough and all four are there. A block that lies wholly under the near cells is not in the list, and one that lies under them in part is marked, because it is cut there. Which way the camera looks is no value of it, so a turn changes nothing.

**What is in memory.** `View::needed` says which blocks have to be loaded from there, the most important one first. The coarser land over a finer block is always among them. So while a finer block is on its way, or when its file cannot be read, the coarser one is seen and there is no gap. Up to eight blocks are on their way at one time and up to eight go in one frame. A block that does not fit into the memory any more is not loaded, and neither is anything behind it in that order. How large a block is with its pictures is known when it is there, so for a moment up to eight blocks can be over the limit.

| Setting | Says | Default |
| --- | --- | --- |
| `far.land` | How many cells away the finest land is seen. Each coarser level is seen twice as far, the coarsest one to the end of the world | 8 |
| `far.things` | How many cells away far things are seen, and three times as far those that are marked for it | 24 |
| `far.trees` | How many cells away far trees are seen | 24 |
| `far.memory` | The most memory of the graphics card, in megabytes: meshes, and each picture once | 350 |

All of them count while playing. The numbers, and that the finer land is the nearer one, are choices of this engine. How the game chooses is not known.

**Whose files.** `nvsim-scenery` says of which worldspace they are: one can take the far land of its parent. In a room nothing of it is seen, and the blocks stay in memory for the way back. A worldspace without files has no far land. The run log says so once and names `raul lod generate`, which makes them. The resource `FarLand` has every file that is left out, with its reason and the mod that it is from.

| What | Tag |
| --- | --- |
| A worldspace that takes the far land of its parent has the same positions as the parent | `[hypothesis]` |
| The blocks for very far are seen further than the others, and what is in one is in the other block of its square too | `[documented]`, rows `fnv-lod-object-block-names` and `fnv-lod-folders` of the [provenance records](../../../notices/lodwright-rs/README.md). How much further is a choice of this engine |
| The picture of far trees, by the name of the worldspace | `[documented]`, row `xedit-tree-lod-files` |

## The light

`src/light/` shows the light and the fog of a room and the lamps around the camera, from the rows of [nvsim-light](../../../crates/nvsim-light). What the numbers of a record mean is in [rooms-and-lamps.md](../../../specs/light/rooms-and-lamps.md), and most of it is a `[hypothesis]`.

**The room.** It is the one in which the camera is, in the same frame in which the camera comes through a door. A room that states no light and one that behaves like the outside write nothing, so there the light of the sky counts.

**The lamps.** Every lamp of a room is in the scene when it is on, and outside every lamp of the cells that are shown and of one more all around. None is ever left out because there are too many. Only the lamps that are other ones now are written again. One that is switched off is out in the frame that shows its tick.

**Flicker and pulse** are functions of the time of the game and of the id of the lamp. So a lamp looks the same on every machine and after a load, and it rests while the game does. They are in [`flicker.rs`](src/light/flicker.rs), which the request `lamp-flicker` will change and nothing else.

| Setting | Says | Default |
| --- | --- | --- |
| `graphics.light-distance` | How many metres away lamps still give light. A lamp gets darker on the last fifth of the way and never goes out at once. With 0 every lamp gives light | 0 |

What is a choice of this engine: that a colour of a record is stored like one of a texture, the speed and the depth of flicker and pulse, that a falloff exponent of 0 or less counts as 1, that a spot without an angle has one of 90 degrees, and that a fog whose far end is not behind its near one is none.
