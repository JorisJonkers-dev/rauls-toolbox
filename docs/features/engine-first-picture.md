# A first picture of the engine

Summary: open a window on a small made-up world that the engine draws under the real sky, and fly through it (`cargo run -p nvengine-render-wgpu --example first_picture`).

A program that shows what the engine can draw so far. Everything in it is made by code when it starts: the models, their
textures, the archive that holds them and the plugin that places them. No game and no file of one is needed.

## State

Built, as an example for whoever works on the engine. It does not show a game: the engine cannot read enough of one yet.

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture
```

The first time it builds Bevy's renderer, which takes some minutes. Then a window opens:

| Key | Does |
| --- | --- |
| W, S, A, D | fly ahead, back, left and right |
| E, Q | fly up and down |
| Left Shift | flies four times as fast |
| Right mouse button | turns the view while it is held |
| Escape | closes the window |

The keys of the clock, the place and the moon are on the page of [the real sky](engine-sky.md), and so is how to write a
picture to a file.

There is a dusty street with houses, two water towers, poles and crates, and in the middle of it a red box that goes up and
down, a blue post and a white fence with holes. All of it throws shadows, which turn with the clock.

To check the middle of that world without a window:

```sh
mise exec -- cargo nextest run -p nvengine-render-wgpu
```

This draws it into memory and compares where each thing is with where it has to be. Nothing is written to the disk.

## What happens

- The program first says what it draws with. When no graphics driver is there, it says so and ends with exit code 1.
- What is seen went the whole way: the plugin is read, the simulation starts, a placed reference becomes a thing in the
  scene, its model is read from the archive, and the renderer draws it.
- The box moves by commands to the simulation, 60 times in a second. It is drawn between its last two places, so it goes
  smoothly at any number of pictures in a second.
- A model that is missing or damaged is seen as a magenta cube, and a texture as magenta and black squares.
- A placed object without a model is seen as nothing. One is right in front of the camera when the program starts.

## Limits and known faults

- It needs Vulkan on Linux, DirectX 12 or Vulkan on Windows, or Metal on macOS.
- On Linux the window goes through X11, also in a Wayland session. Without a display the program stops with a message of
  the window library.
- One light from the sun or the moon and one from the whole sky. No smooth edges and no water.
- Models rest. What a skeleton moves, particles and animation are left out, and so is every texture but the one with the
  colours.
- Nothing turns, and nothing has a size of its own yet. The order in which the game applies the angles of a placed object is
  still an open question.

## Where it lives

- Crate: [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/), with the program in `examples/first_picture/`.
- What it draws comes from [`nvengine-render`](../../engine/crates/nvengine-render/), and the models from
  [`nvengine-assets`](../../engine/crates/nvengine-assets/).
- Design: [docs/design/engine-side.md](../design/engine-side.md), section Rendering.
- Tests: `engine/crates/nvengine-render-wgpu/tests/picture.rs`.
