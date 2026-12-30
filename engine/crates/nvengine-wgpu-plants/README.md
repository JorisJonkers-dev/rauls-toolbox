# nvengine-wgpu-plants

Grass and trees, drawn by the graphics card and moved by the wind. It is a [part](../nvengine-wgpu-seam/README.md#a-part) of the backend that draws: it reads the grass, the trees and the wind of the [`Scene`](../nvengine-render) and nothing else of the engine.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md).

| Item | Is |
| --- | --- |
| `PlantsPlugins` | The one plugin group of this crate. It comes after the plugins that draw, which bring the seam with them. |
| `Field` | The plants that are laid out for the card: how many, and whether all of them are there |
| `Wind` | The wind of this frame, for others that let something swing |

Where grass grows is not its business: [nvsim-scenery](../../../crates/nvsim-scenery) has the rule, and [nvengine-places](../nvengine-places) puts it into the scene.

## The settings

| Setting | On the page | Values | Default |
| --- | --- | --- | --- |
| `graphics.grass-distance` | Grass distance | 0 to 300 metres. With 0 there is no grass | 50 |
| `graphics.grass-density` | Grass density | 0 to 200 percent of what the files say. With 0 there is no grass | 100 |
| `graphics.foliage-quality` | Foliage quality | `low`; `high`: the light of the sun comes through leaves and blades, and grass is darker at the ground | `low` |

They go with the step of quality of the whole picture:

| Style | Low | Medium | High | Ultra |
| --- | --- | --- | --- | --- |
| Original | 30 m, 50 percent | 50 m, 100 percent | 70 m, 100 percent | 90 m, 100 percent |
| Enhanced | 45 m, 60 percent | 70 m, 100 percent, `high` | 100 m, 100 percent, `high` | 180 m, 160 percent, `high` |

The first number is the distance, the second one the density. The foliage quality is `low` where nothing is said.

Times of a Radeon RX 7900 XTX, by the [example](#the-example) at noon and with a low sun, 1600x900. Every time is what the picture takes more than the same one without plants, at the highest clock of the card: the shortest of 12 rounds. No other card was measured.

| Style and preset | Plants | Grass and trees | Shadows of the trees |
| --- | --- | --- | --- |
| Original, Low | 9,205 to 13,524 | 0.04 ms | 0.02 to 0.05 ms |
| Original, Medium | 41,787 to 47,070 | 0.08 to 0.09 ms | 0.02 to 0.04 ms |
| Original, High | 64,338 to 64,504 | 0.10 to 0.11 ms | 0.03 to 0.06 ms |
| Original, Ultra | 74,871 to 78,934 | 0.11 to 0.13 ms | 0.04 to 0.07 ms |
| Enhanced, Low | 16,553 to 22,591 | 0.05 to 0.06 ms | 0.01 to 0.05 ms |
| Enhanced, Medium | 64,338 to 64,504 | 0.11 to 0.12 ms | 0.02 to 0.03 ms |
| Enhanced, High | 84,837 to 97,490 | 0.13 to 0.27 ms | 0.06 ms |
| Enhanced, Ultra | 343,933 to 377,610 | 0.26 to 0.52 ms | 0.06 to 0.09 ms |

## How it looks

**Which shape stands here** is apart from **where it stands and how it moves**. A shape is triangles with a picture (`shape.rs`): a model of the files for grass, two crossed pictures for a tree. Blades and leaves that are solid can take their place later, and nothing else changes.

**One batch.** All plants of a kind are in one list on the card, 32 bytes for each. Up to 128 that stand together are a patch, which is left out as a whole when it is out of view or too far. A patch has a mesh with 8, 16, 32, 64 or 128 copies of the shape, whichever is enough for what is left of it at its distance. So all patches of a kind go to the card at once.

**Thinner with the distance.** From a fifth of the distance on, more and more plants are left out, and those that stay get up to 1.8 times as wide. Each has a rank for that, which never changes. One that goes gets smaller until it is gone. So there is no line where the grass ends, and with a distance of 50 metres the last blade stands a little before that.

**The holes in a picture.** The smaller copies of a picture lose the alpha of thin blades, so the alpha counts for more in them, or grass would be bald from afar. A picture is not read up to its edges either: beyond them its other side begins, and the roots of the blades would float above their tips. Some models of grass have tips that lie above their picture, by up to a tenth of its height `[observed]` (the corners of the 23 models of grass of *Tale of Two Wastelands*; the first rows of these pictures are empty, and the last ones are full of roots). There the picture ends with its edge. That the game draws nothing there is a `[hypothesis]`. With MSAA the alpha says in how many samples of a pixel a blade is, which makes its edge smooth. The picture of a tree is coarse for somebody who stands before it, so near the player its outline follows a curve through the points of the picture and has no stairs.

**Light.** The lamps, the fog and the light around are those of every other surface. The sun shines on a leaf, and with `high` through it: most when one looks against the sun, and more in green and yellow than in blue. A blade is lit for the greater part like the ground on which it stands, and a tree like a round crown. Without that every card has a brightness of its own. The scene says how many times as bright as its picture a tree is. The shadow on a leaf is looked up once, not in many places as on a wall.

**A tree** is two pictures that cross. One that is seen from its edge is a line, so it is cut from both sides until it is gone. What is left of it is the middle of the same tree that the other one shows from the front then. The cut goes along clumps of leaves, because a straight one is seen from close by. From afar, where a clump is smaller than a pixel, it is straight, or it would flicker. The view of the sun is another one than that of the camera, and in its shadow both are there. Trees throw shadows, and grass throws none.

## The wind

`src/wind.wesl` says what the wind does to a thing that stands or hangs in it. `src/wind.rs` has the same rule in plain Rust, and the tests hold it. Neither needs anything else of the crate, so flags, cloth, signs and hanging lamps can use them.

- **Gusts** run over the land with the wind: large ones 16 metres wide, and slower small ones 4 metres wide on top. They come with 12 metres in a second in a wind of full strength. Between two of them 0.3 of the wind blows. Plants that stand side by side move together, and a wave goes through the meadow.
- **A blade bends from its root** along a part of a circle. It keeps its length, so its tip comes down when it leans.
- **A tree sways as a whole**, and its leaves flutter besides.
- **Strength and direction are those of the scene**, and [nvengine-places](../nvengine-places/README.md#the-wind) puts those of the weather there. Without wind nothing moves. How often grass swings is in its record.

How strong a wind bends grass is a choice of this engine, and so are the size and the speed of the gusts. That the number of a record counts tenths of a second is a `[hypothesis]`: the 45 kinds of grass of both games have 10 to 100 there `[observed]` (the records, read on 2026-12-27), and as seconds one swing would take up to 100 of them.

## The example

```sh
mise exec -- cargo run -p nvengine-wgpu-plants --example meadow -- <folder>
```

It draws the meadow by the made-up village at noon and with a low sun. Words after the folder change what is seen, and `bench=5` measures each step on your card. A word that it does not know shows the list of all.

## Tests

`tests/drawn.rs` draws small meadows and needs a graphics driver. Without one it says so and passes.
