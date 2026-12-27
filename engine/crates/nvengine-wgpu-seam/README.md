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
| `nvengine_wgpu_seam::place` | The piece of shader that every material of a place calls: `in_place`, for the light around and the fog |
| `nvengine_wgpu_seam::light` | The piece for a material that is lit: `lit`, for the light of the sun and of the lamps |
| `nvengine_wgpu_seam::gloss` | The piece for a material whose files have gloss: `reflectance_of` or `reflectance_by_colour`, and `roughness_of`, give Bevy's `PbrInput` its numbers |
| `nvengine_wgpu_seam::surface::bumps` | The piece for a material whose files have directions: `way_of` reads one, and `in_world` turns it to where the texture lies |
| `SceneSun`, `SceneLamp` | The marks of the entities that are the light from one side and the lamps |
| `CameraNeeds` | What the parts need of the camera: a picture of the depths, and colours brighter than white |
| `alone` | An app in which a part draws into memory without the backend, for its tests |

## A part

A part is a Bevy plugin. It reads the [`Scene`](../nvengine-render) and nothing else of the engine.

1. **Its systems** are in `PartSystems`. They bring entities of its own up to date with what the scene lists as changed.
2. **Its materials** have `ViewBuffer` as a storage buffer. The values change in every frame and the materials do not.
3. **Its shaders** work out the colour of a pixel and give it to `in_place`, with the share of the light around that the surface gives back. So the light around and the fog are the same on every surface. A surface that the sun and the lamps light fills Bevy's `PbrInput` and calls `lit`, whose answer is what `in_place` takes. One that shines by itself gives its colour to `in_place` alone.
4. **What it needs of the camera** it sets in `CameraNeeds` when it is built. Every camera of the scene gets it, also one that was there before the part.

`tests/part.rs` has the smallest one. Its shader is `tests/square.wesl`.

## What the shaders do

| File | Holds | Whose |
| --- | --- | --- |
| `place.wesl` | `in_place`: adds the light around, takes away what a negative lamp takes, and never goes below black. Then it lays the fog over it. Past the end of a place there is nothing but its fog. | Ours |
| `fog.wesl` | `fog_curve`: how the fog grows from its near end to its far one, with the power of the record. A power of 1 is a straight line. | Ours, a `[hypothesis]`: the request `fog-curve` |
| `falloff.wesl` | `lamp_falloff`: how the light of a lamp gets less, by its radius and its exponent | Ours, a `[hypothesis]`: the request `lamp-falloff` |
| `gloss.wesl` | `reflectance_of` and `roughness_of`: how strongly and how widely a surface shines, by the gloss and the exponent of its files | Ours, a `[hypothesis]`: the request [`nif-surface-gloss`](../../../specs/observations/nif-surface-gloss.md) |
| `surface/bumps.wesl` | `way_of`, `along_corners`, `along_pixels` and `in_world`: from the numbers of a texture of directions to a direction in the world, with the directions of the corners or without them | Ours. Which way the numbers go is `[observed]`, claims C18 and C20 of [surfaces](../../../specs/nif/surfaces.md) |
| `light.wesl` | `lit`: the sun and every lamp that reaches the pixel. Which lamps those are, the shadows, the cone of a spot, the light of the sun and the gloss come from functions of Bevy. That a lamp follows `lamp_falloff`, that it can take light away, and that a white wall close to a white lamp is white are ours. | Both |

An answer to one of the three requests changes one file.

## Who fills it

The backend puts `SceneCamera` on its camera, adds `SeamPlugin`, and writes `ViewValues` before `PartSystems`. `ViewValues::of` works them out from a frame. In `alone` the app does it.

The sun and the lamps are not among the values, because Bevy has lights of its own, and every shader finds them with the view. The backend makes one light of Bevy with `SceneSun` and one with `SceneLamp` for each lamp of the scene. The exponent of a lamp stands where Bevy has the size of a lamp.

The light of a sky is worked out by the backend, so `ViewValues::of` has none for it.

## Tests

The unit tests need no graphics card. `tests/part.rs` draws a made-up part through the seam and counts pixels: a lamp of the scene is a square of its colour, in its place and in its size, as seen from the camera of the scene. The shader draws the square without its colour when one of the values of the view is another than the one that the scene has. Then the square is white, and the test compares the light around and the fog on it with numbers that are worked out by hand.

A part writes its test in the same way: `alone::main` runs one function, which begins with `alone::app` and looks at `alone::picture`. Where there is no graphics driver, the test has the name `all_left_out_because_there_is_no_graphics_driver`.

## Open

- What `can_draw` in `src/alone.rs` asks is what `adapter` of the backend asks too. The backend links this crate now, so one of the two can go.
- Soft edges of the shadow of a lamp need its size, and `lit` reads the exponent of the lamp from there. Who adds them has to find another place for one of the two.
- A part that needs one more value of the view has to ask for it here, so that every part has the same.
