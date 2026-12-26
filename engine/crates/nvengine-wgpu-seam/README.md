# nvengine-wgpu-seam

What the backend that draws and its parts share. A **part** draws one kind of thing with shaders of its own, such as water or grass, and is a crate of its own beside [nvengine-render-wgpu](../nvengine-render-wgpu). With this crate a part is built and tested without that backend.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md#parts).

| Item | Is |
| --- | --- |
| `SeamPlugins` | The one plugin group of this crate. Who adds Bevy's renderer adds it after that and before the parts. A part does not add it. |
| `SceneCamera` | The mark of the camera through which the scene is seen |
| `PartSystems` | The set in which the systems of a part find the scene of this frame, in `Update` |
| `ViewValues` | What every surface of a place shares: the time, the light around, the fog, the wind, and the square of near cells |
| `ViewBuffer` | The same on the graphics card, as one buffer that every material has among its bindings |
| `nvengine_wgpu_seam::place` | The piece of shader that every material of a place calls: `in_place` |
| `CameraNeeds` | What the parts need of the camera: a picture of the depths, and colours brighter than white |
| `alone` | An app in which a part draws into memory without the backend, for its tests |

## A part

A part is a Bevy plugin. It reads the [`Scene`](../nvengine-render) and nothing else of the engine.

1. **Its systems** are in `PartSystems`. They bring entities of its own up to date with what the scene lists as changed.
2. **Its materials** have `ViewBuffer` as a storage buffer. The values change in every frame and the materials do not.
3. **Its shaders** work out the colour of a pixel and give it to `in_place`, with the share of the light around that the surface gives back. So the light around and the fog are the same on every surface.
4. **What it needs of the camera** it sets in `CameraNeeds` when it is built. The camera gets it when it is there, so a part joins before the first frame.

`tests/part.rs` has the smallest one. Its shader is `tests/square.wesl`.

**`in_place` changes nothing yet**: it gives back the colour that it gets. The light of a place gives it its body, and then every part has the fog without a change of its own.

## Who fills it

The backend puts `SceneCamera` on its camera, adds this group, and writes `ViewValues` before `PartSystems`. `ViewValues::of` works them out from a frame. It does not do so yet, because nothing needs it before the first part. In `alone` the app does it.

The sun and the lamps are not among the values, because Bevy has lights of its own, and every shader finds them with the view.

The light of the plain sky is a constant of the backend, so `ViewValues::of` has none for it.

## Tests

The unit tests need no graphics card. `tests/part.rs` draws a made-up part through the seam and counts pixels: a lamp of the scene is a square of its colour, in its place and in its size, as seen from the camera of the scene. The shader draws nothing when one of the values of the view is another than the one that the scene has.

A part writes its test in the same way: `alone::main` runs one function, which begins with `alone::app` and looks at `alone::picture`. Where there is no graphics driver, the test has the name `all_left_out_because_there_is_no_graphics_driver`.

## Open

- What `can_draw` in `src/alone.rs` asks is what `adapter` of the backend asks too. When the backend links this crate, one of the two can go.
- A part that needs one more value of the view has to ask for it here, so that every part has the same.
