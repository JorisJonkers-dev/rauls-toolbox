# nvengine-wgpu-far

The far land, from the edge of the near cells to the horizon: land, things and trees. It is a [part](../nvengine-wgpu-seam/README.md#a-part) of the backend that draws: it reads the blocks, the far trees and what is near of the [`Scene`](../nvengine-render) and nothing else of the engine.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md), package V5.

| Item | Is |
| --- | --- |
| `FarPlugins` | The one plugin group of this crate. It comes after the plugins that draw, which bring the seam with them. |
| `Blocks` | The blocks of land and of things that are drawn: how many, and whether all of the scene are. A loading screen can wait for it. |
| `Trees` | How many far trees are drawn |
| `NearGround` | How many quarters of the near ground are not drawn yet |
| `NearThings` | How many near things are not drawn yet, for which the far ones of their cell stay |

Which block belongs in the picture, and which files are in memory, is not its business: [nvengine-places](../nvengine-places/README.md#the-far-land) says so, with the settings `far.land`, `far.things`, `far.trees` and `far.memory`. It draws no far water either. That is [nvengine-wgpu-water](../nvengine-wgpu-water).

## Nothing twice, and no gap

**The land** is cut where the near ground is drawn, and not where a cell is near. A quarter of a cell is drawn only when its pictures are there, and until then the far land stays in its place. `near.rs` keeps a map with one bit for each quarter, and the shader leaves out each pixel whose quarter has its bit. Only the few blocks under the edge have the shader that asks.

**A thing** in a block belongs to one of its 16 cells, and the file has a table that says to which: row `game-object-block-segments` of the [provenance records](../../../notices/lodwright-rs/README.md). Each corner has the number of its cell, and each block a tag with a bit for each cell that shows nothing. A triangle of such a cell is nothing in the vertex shader already. So a change of cells writes one number and no mesh. A near cell gets its bit when the models of its near things and their pictures are there (`twins.rs`), and until then its far things stay. A near thing whose model was there at once is drawn twice for these few frames, in the same place.

**A tree** in a near cell is not in the scene.

**Walls.** Where a coarse block meets a fine one, or the far land the near ground, their heights differ along the edge, and one would see the sky between them. A wall goes down from the edge there, in the colours of the edge. The files of the games have such walls below each side of each block `[observed]` (all 2,720 blocks of the two large worldspaces). They have none where the near cells end, so `rim.rs` makes that one, and it makes all of them for a block without its own.

## How it looks

One shader draws land, things and trees. The light is that of the sun and the moon as every other surface has it, the fog and the light around come from the seam, and no lamp reaches so far. Nothing here throws a shadow, and no shadow is looked up.

| What | Tag |
| --- | --- |
| The picture of the directions of a block of land counts in the world and not on the slope: red is the east, green the north and blue is up | `[observed]`, the pictures beside the slopes of the same land |
| The files leave the land out below lakes: 98.9 and 99.3 percent of the area without land at the finest level lies under the water of its block | `[observed]`, the two large worldspaces |
| Below which alpha nothing of a far thing or a far tree is drawn: 0.3. The files ask for none, and with 0.5 the tops of masts are gone | a choice; what the game takes is a `[hypothesis]` |
| A far tree is two pictures that cross, turned by its place, and as bright as flat ground | a choice; how the game draws it is a `[hypothesis]` |

To observe: does a far mast of the game lose its thin parts with the distance, and is a far tree one picture that turns to the camera or two that stand still?

## What it costs

Little, because it stands still. A frame in which the camera only turns or walks inside of a cell does nothing in the main world. Where the card can, all blocks are in one list with their pictures, so land and things need 8 draw calls. The mirror of the water draws each part on its own.

Measured in *Tale of Two Wastelands* on a Radeon RX 7900 XTX with 1920x1080, Ultra and the style Enhanced, with nothing else on the machine: the same picture with the far land and without it. The first two rows are two runs each, the others one.

| Place | `far.things` | Graphics card | of that the water mirror | Render world | Draw calls |
| --- | --- | --- | --- | --- | --- |
| Mojave, from the ground and from 100 metres above it | 24 | 0.0 to 0.3 ms | 0.00 | 0.10 to 0.21 ms | 8 |
| Capital Wasteland, the same | 24 | 0.34 to 0.41 ms | 0.17 to 0.19 | 0.19 to 0.69 ms | 184 |
| Capital Wasteland, from the ground | 20 | 0.22 ms | 0.13 | below the noise | 146 |
| Capital Wasteland, from 110 metres above it | 20 | 0.27 ms | 0.13 | 0.15 ms | 146 |

The limit is 0.3 ms of the card, so the default of `far.things` is 20 cells. From the ground the ruins on the horizon are the same as with 24. The mirror is half of it, because it draws the far blocks one by one.

## Tests

`tests/drawn.rs` draws made-up blocks into memory: land that is cut, things that go with their cell and not before the near ones are there, trees with holes, the light and the walls. It needs a graphics driver and says so when there is none. The walk over three cells and back, where no frame may have a gap, is in [`nvengine-app`](../nvengine-app/tests/drawn/far.rs), because only there the whole engine is together.
