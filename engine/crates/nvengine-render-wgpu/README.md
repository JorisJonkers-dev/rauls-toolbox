# nvengine-render-wgpu

The backend that draws. It takes the scene of each frame from [nvengine-render](../nvengine-render) and draws it with Bevy's renderer on wgpu. No other crate of the engine needs that renderer, and none sees it.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering).

| Item | Is |
| --- | --- |
| `WgpuPlugins` | The one plugin group of this crate, with the parts of Bevy that draw. It switches the backend on. |
| `Target` | Where the pictures go: to a window, or to memory |
| `WgpuBackend` | The `RenderBackend`. It writes down what a frame changes. |
| `Picture` | Resource: the last picture that went to memory, to count its pixels |
| `adapter` | The name of what there is to draw with, or nothing. Bevy stops the program when there is nothing, so a program asks here first. |

## A frame

Bevy draws entities. The systems of this crate run after the stage `Present` and bring entities of their own up to date with what the backend was given:

1. **What changed** is made, moved or removed. Nothing else is touched, so Bevy sends nothing else to the graphics card.
2. **A thing whose model is on its way** gets its parts when the model is there. Things with one model share its meshes and materials.
3. **What moves** stands between its places after the last two ticks, as far as `SceneFrame::fraction` says.
4. **The camera** goes where the frame is seen from.

When another backend takes its place, everything that it drew goes.

## What it can do

`RenderCaps` says it: one material model, `Plain`, and no ray tracing. The plain material has the texture with the colours, the colours of the vertices and light that comes back in every direction alike.

There is one sun and one light from the whole sky. Their direction, their strength and the colour of the background are constants in `src/draw.rs`. They are a choice of this engine and say nothing about the game. Shadows, smooth edges and other additions are off, and there is no setting for them yet.

## Tests

The unit tests read the entities and need no graphics card.

## Open

- **Nobody lists this group.** `nvengine-app` gets it with the program that plays a game.
- A backend tells nothing after a frame, such as how long it took.
- The compressed formats of textures need a graphics card that has them, as those of desktops do. What happens on one without them was not tried.
- What an alpha mixes is drawn in the order of the distance of its middle, as Bevy does it.
- A picture of a window is not checked by a test, because the machines of the checks have no screen.
