# nvengine-render-wgpu

The backend that draws. It takes the scene of each frame from [nvengine-render](../nvengine-render) and draws it with Bevy's renderer on wgpu. No other crate of the engine needs that renderer, and none sees it.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering).

| Item | Is |
| --- | --- |
| `WgpuPlugins` | The one plugin group of this crate, with the parts of Bevy that draw. It switches the backend on. |
| `Target` | Where the pictures go: to a window, or to memory |
| `WgpuBackend` | The `RenderBackend`. It writes down what a frame changes. |
| `Picture` | A picture in memory, to count its pixels. `Picture::of` draws one frame and waits for it. |
| `adapter` | The name of what there is to draw with, or nothing. Bevy stops the program when there is nothing, so a program asks here first. |

[A first picture](../../../docs/features/engine-first-picture.md) says how to see it.

## A frame

Bevy draws entities. The systems of this crate run after the stage `Present` and bring entities of their own up to date with what the backend was given:

1. **What changed** is made, moved or removed. Nothing else is touched, so Bevy sends nothing else to the graphics card.
2. **A thing whose model is on its way** gets its parts when the model is there. Things with one model share its meshes and materials.
3. **What moves** stands between its places after the last two ticks, as far as `SceneFrame::fraction` says.
4. **The camera** goes where the frame is seen from.

When another backend takes its place, everything that it drew goes.

## A picture in memory

With `Target::Memory` nothing is drawn until `Picture::of` asks for it. It lets the app draw, copies that frame and waits for the copy. So a picture is always of a frame that began after the call, however far the graphics card is behind. A frame that asked for a shader which was not there yet does not count, and the next one is drawn.

With some drivers the shaders are most of the time of a check: Bevy compiles 45 of them for a simple scene, most of them for effects that this crate does not use, and has no switch for that. So a check compiles them on every core.

## What it can do

`RenderCaps` says it: one material model, `Plain`, and no ray tracing. The plain material has the texture with the colours, the colours of the vertices and light that comes back in every direction alike.

There is one sun and one light from the whole sky. Their direction, their strength and the colour of the background are constants in `src/draw.rs`. They are a choice of this engine and say nothing about the game. Shadows, smooth edges and other additions are off, and there is no setting for them yet.

## Tests

The unit tests read the entities and need no graphics card.

`tests/picture.rs` draws the made-up world of the example into memory and looks at the numbers: where the pixels of one colour are, and whether that is where the camera has to see the thing. Drivers round differently, so the edges have room for two pixels and no test compares one pixel with a number. It runs with a driver that draws without a graphics card too, such as llvmpipe of Mesa. It is one test with several steps on one app, because each app compiles its shaders anew. Where there is no driver at all, this program has another test in its place, and the name says so: `all_left_out_because_there_is_no_graphics_driver`.

`WGPU_ADAPTER_NAME=llvmpipe` picks a driver by a part of its name. That is a variable of Bevy.

## Open

- **Nobody lists this group.** `nvengine-app` gets it with the program that plays a game.
- A backend tells nothing after a frame, such as how long it took.
- The compressed formats of textures need a graphics card that has them, as those of desktops do. What happens on one without them was not tried.
- What an alpha mixes is drawn in the order of the distance of its middle, as Bevy does it.
- A picture of a window is not checked by a test, because the machines of the checks have no screen.
