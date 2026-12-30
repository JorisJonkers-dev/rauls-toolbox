# The far land in the engine

Summary: behind the cells around you, the land, the buildings and the trees go on to the horizon.

Near you the engine shows everything as it is: a square of cells, as many as you chose. Behind them it shows simpler copies: land in
blocks that get coarser the farther away they are, large things such as houses, towers and masts, and trees as flat pictures. So
you see the mountains and the next town, and you see where you are going.

## State

Partly built. Far land, far things and far trees are drawn in every game that has the files for them. Missing: windows and signs that
are lit at night, and shadows of far hills. The [far water](engine-water.md) is drawn by the water of the engine and not by this.

## How to use it

There is nothing to switch on. The files are part of the original game, and [Raul makes better ones](lod-generation.md) for your own
mods. The far land is there as soon as a game starts.

In a program of the engine there are four [settings](engine-settings.md) for it. The first three show you beside the setting what
they change:

| Setting | Values | Default |
| --- | --- | --- |
| `far.land`, "Distant terrain detail": how far the finest land goes. Behind it the land gets coarser in three steps, and it always goes to the end of the world | 1 to 32 cells | 8 |
| `far.things`, "Distant objects": how far you see buildings and other large things. The largest are seen three times as far. With 0 there are none | 0 to 128 cells | 20 |
| `far.trees`, "Distant trees": how far you see trees. With 0 there are none | 0 to 128 cells | 24 |
| `far.memory`, "Distant terrain memory limit": the most memory of the graphics card for all of it, in megabytes | 32 to 4096 | 350 |

A cell is 59 metres long. All of them count at once.

## What happens

- **Nothing is there twice.** The far land is cut out where the near ground is, and a thing or a tree in a near cell has no far copy.
- **There is no gap while you walk.** When a cell comes near, its far land stays until the ground of the cell is drawn, and its far
  houses stay until the near ones are.
- Far land has the sun, the moon, the fog and the hour of the place. It throws no shadow and has none on it.
- Inside a house nothing of it is seen, and it is there again at once when you come out.
- **Without files.** A world that has no files for far land ends behind the last cell. One that has no list of far trees has no trees
  there. The run log says so once for each world, and names the command that makes the files: `raul lod generate`.

## Limits and known faults

- *Tale of Two Wastelands* has no lists of far trees. There the bushes of both wastelands end with the near cells until Raul has made
  such lists.
- A lake has no land below it in the files of the games. Without the [water of the place](engine-water.md) one looks through it at the
  sky.
- While the last models of a cell are read, a house of it can be there near and far at once, in the same place. That takes a few
  frames, and from so far away it does not show.

## Where it lives

- Crate: [`nvengine-wgpu-far`](../../engine/crates/nvengine-wgpu-far/), with how each part is worked out and what it costs.
- Which block is seen, and what is in memory: [`nvengine-places`](../../engine/crates/nvengine-places/README.md#the-far-land).
- The files: [`nvdata-lod`](../../crates/nvdata-lod/).
- Component: [nvengine](../components/nvengine.md).
- Tests: `engine/crates/nvengine-wgpu-far/tests/drawn.rs` draws made-up blocks, and `engine/crates/nvengine-app/tests/drawn/far.rs`
  walks over three cells of a made-up world and back, and looks for a gap in every frame.
