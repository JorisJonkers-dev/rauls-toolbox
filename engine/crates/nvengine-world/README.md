# nvengine-world

What the plugins place in the world: each placed reference as an entity, the land of the cells, and which of both is near the camera.

Role: `adapter`. The design is in [engine-extension.md](../../../docs/design/engine-extension.md#the-engine-mirror-d15). [nvsim-world](../../../crates/nvsim-world) owns the reference, and [nvengine-mirror](../nvengine-mirror) says how an entity follows it.

| Item | Is |
| --- | --- |
| `WorldPlugins` | The one plugin group of this crate |
| `PlacedReference` | Component: which reference an entity shows, and its base object |
| `Stands` | Component: where a reference is in this frame, how it is turned and how large it is |
| `ReferenceMirror` | The mirror. It writes `PlacedReference` and `Stands`. |
| `Cells` | Resource: the land of every cell that has one, by its place |
| `Near`, `Things`, `Spot` | Which cells are shown, what is in each of them, and the place of a cell |
| `CameraSpace` | Resource: the worldspace or the inner cell in which the camera is |
| `CameraSystems` | The set of the systems that say where the camera is, between the stages `Mirror` and `Present` |
| `CELLS_AROUND` | The setting `world.cells-around`: how many cells are shown on each side of the camera, 1 to 16, at first 4 |
| `axes` | `to_bevy`, `direction_to_bevy` and `to_plugin`: from the axes and the unit of a plugin file to those of Bevy, and back. `turn_to_bevy`: the same for the three angles of a thing |

`Stands` is between the last two places of the reference, as far as the frame is between the last two ticks, and it is turned between the last two turns, the short way round. Its scale is the size of the reference, which nothing in play changes yet. One that went into another space in that tick, as through a door, is there at once. In Bevy X points to the right, Y up and Z towards the viewer. One unit is one metre here.

`Stands` holds a `Transform` and is not one. Bevy looks through every bare `Transform` in each frame, several times, to find what moved. A game has some hundred thousand references, of which a few thousand are near and nearly none ever moves, so that took a quarter of what the processor did in a frame. Only what is drawn has a `Transform`. Who wants to know which references are elsewhere than in the last frame asks `RowHistory` of [nvengine-mirror](../nvengine-mirror).

## Where the camera is

[nvengine-actors](../nvengine-actors) writes `CameraSpace` and the place of the camera, from the body of the player, in the set `CameraSystems`. These read them: [nvengine-sky](../nvengine-sky) and the kinds of [nvengine-places](../nvengine-places) after that set, and [nvengine-render](../nvengine-render) in the stage `Present`. Another reader between the two stages says `.after(CameraSystems)` too. Otherwise a frame can show the place on the other side of a door in the light of this one.

## What is near

A cell of a worldspace is shown when it is at most so many cells from that of the camera as the setting says, along either axis. It goes when it is two cells further away than that, and not one. So a camera that goes back and forth over a border makes nothing come and go. When the setting changes, what is too far away goes at once. In an inner cell all of it is shown, and nothing else.

`Near` works that out only when the camera comes to another cell, and `Things` finds what is in a cell that comes near without a look at all others. A thing counts to the cell in which its position is, because a persistent reference of a worldspace belongs to a cell that stands for all of it.

This is a rule of this engine about what it shows. It says nothing about the game, and the simulation is not told: what is far away goes on as before, and no hash changes.

The cells come from the simulation when a game starts and after a load, because nothing in play changes them. The land is shared with it and not copied.

## Open

- **What was made in play is always shown**, in every space. No command says yet where it makes a thing, and a thing in the wrong place is easier to find than one that is missing.

- **Which way X and Y point is a `[hypothesis]`**: claim C5 of [placed-reference.md](../../../specs/records/placed-reference.md) has X grow to the east and Y to the north. The request [placed-axes-from-map-bounds](../../../specs/observations/placed-axes-from-map-bounds.md) settles it. When it says something else, one table in `src/axes.rs` changes.
- **The order of the three angles of a thing is a `[hypothesis]`**: claim C10 on the same page. The request [placed-rotation-order](../../../specs/observations/placed-rotation-order.md) settles it, and then `turn_to_bevy` in `src/axes.rs` changes, together with `Turn::axes` of [nvsim-world](../../../crates/nvsim-world). A test holds that both give the same.
- **An entity has a place and no mesh.** What is seen of it is in the scene of [nvengine-render](../nvengine-render), which a backend draws.
- **What is switched off has an entity and is not hidden here.** Its row gives no model, and the scene leaves out everything without one, so it is gone from the picture in the same tick. Whoever hangs something else on an entity, like a light or a sound, asks `is_disabled` of the row.
