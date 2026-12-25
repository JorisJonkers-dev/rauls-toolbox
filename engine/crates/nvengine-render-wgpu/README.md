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

## The ground

Each quarter of a cell is one mesh with 512 triangles and one material. The material is Bevy's own with other colours (`src/ground.wesl`), so the ground takes the light, and shadows when a light throws them, like everything else.

The colour of a pixel starts as the first texture of the quarter. Then each layer is mixed over it by its opacity at that place, in their order, and at the end it is multiplied by the colour of the points. The opacities of four layers are one picture with a pixel for each of the 17 by 17 points, which the graphics card mixes between them. So each point has what the plugin states. A layer that covers nothing at a pixel is not read there.

What this engine chose, because nothing is known about the game:

- **Eight layers for a quarter.** The editor makes no more, by claim C19 of [cell-world-land](../../../specs/records/cell-world-land.md). When a plugin has more, the first eight are drawn and the rest is left out.
- **A texture is there once in 3.7 metres**, eight times along a side of a quarter.
- Light is mixed, and not the numbers of the file. In the middle between two textures that is a little brighter.
- A quarter without a texture has a plain colour, and so has a layer whose land texture names no file. That the ini file of the game names a texture for the first case is a `[hypothesis]` (claim C21), and it is not read yet. A file that is named and missing is seen as magenta and black squares, like on a model.

A cell comes and goes as four entities, four meshes, four materials and at most eight small pictures. A test flies over a hundred cells and finds no more of them than those near the camera.

## The sky

The plain sky is one colour behind everything, with a sun and a light from the whole sky that never change. It is two constants and no entity. While the real sky is switched off nothing is made, sent or drawn for it. Its two materials stay registered with Bevy.

A real sky is two entities, and both are behind everything else that is drawn:

1. **The air, the Milky Way, the sun and the moon** are one triangle over the whole picture (`src/sky.wesl`). A pixel works out in which direction it looks, and what is there. The moon is a ball: the pixel asks which point of it is seen, looks that up in the map, and lights it from the side of the sun. Nine looks in a pixel make its edge smooth, and only the pixels at the moon do them.
2. **Each star is a small square** that the graphics card puts in its place (`src/stars.wesl`). The squares go to the card once a year. Turning the sky is one matrix. A star behind the moon or below the horizon has no size. A bright one gets a larger square, and its middle is never much brighter than white, so its edge stays soft.

What it takes:

| When | What happens |
| --- | --- |
| The first frame with a real sky, also after it was off | The maps of the moon and of the Milky Way are read and get their smaller pictures, and the squares are made: about 200 ms in a debug build, nearly all of it for the Milky Way. It belongs where a game loads. |
| The sky turned enough to be seen, about every two seconds of the clock of the game | The numbers of both materials and of the two lights are written, less than a kilobyte |
| Any other frame | Nothing is made and nothing is sent. Drawing it takes less than the 0.3 ms by which two measurements differ, for 1920 by 1080 pixels on a Radeon RX 7900 XTX, and 18 ms with llvmpipe, which has no graphics card. |

The Milky Way is less than 0.1 ms of that on the same card, and 2 ms with llvmpipe. Its map keeps 45 MB on the card, and that of the moon 11 MB. A star is spread over a pixel or two by a fixed amount, because a point would come and go between two pixels.

## Shadows

Under a real sky the one light throws shadows, from the sun by day and from the moon at night. Bevy draws the world for that three more times in each frame, as seen from the light: up to 15, 47 and 150 metres from the camera, each into 2048 by 2048 points. Farther away there is no shadow. When neither of the two is up nothing of it is drawn, and never under the plain sky. The direction, the colour and the strength come with the scene. The light goes out before it comes from the other one, so no shadow jumps.

The street of the example takes 0.7 ms more with them on the Radeon RX 7900 XTX at 1920 by 1080 pixels, and 12 ms more with llvmpipe. That is measured over the whole frame, with the work of the processor, and with a flat plate under the street in the place of the hills. It grows with the number of things that are close, because each is drawn again. The three pictures keep 50 MB on the card. A frame at 60 pictures in a second has 16.7 ms, and shadows may take up to 2 ms of them on such a card. Nothing makes them less detailed by itself when they take longer.

## A picture in memory

With `Target::Memory` nothing is drawn until `Picture::of` asks for it. It lets the app draw, copies that frame and waits for the copy. So a picture is always of a frame that began after the call, however far the graphics card is behind. A frame that asked for a shader which was not there yet does not count, and the next one is drawn.

With some drivers the shaders are most of the time of a check: Bevy compiles 45 of them for a simple scene, most of them for effects that this crate does not use, and has no switch for that. So a check compiles them on every core.

## What it can do

`RenderCaps` says it: one material model, `Plain`, and no ray tracing. The plain material has the texture with the colours, the colours of the vertices and light that comes back in every direction alike.

There is one light from the sun or the moon and one from the whole sky. Under the plain sky their direction, their strength and the colour of the background are constants in `src/draw.rs`. They are a choice of this engine and say nothing about the game, and there are no shadows. Smooth edges and other additions are off, and there is no setting for them yet.

## Tests

The unit tests read the entities and need no graphics card.

`tests/picture.rs` draws the made-up world of [nvengine-testkit](../nvengine-testkit), which the example shows too, into memory and looks at the numbers: where the pixels of one colour are, and whether that is where the camera has to see the thing. Drivers round differently, so the edges have room for two pixels and no test compares one pixel with a number. It runs with a driver that draws without a graphics card too, such as llvmpipe of Mesa. It is one test with several steps on one app, because each app compiles its shaders anew. Its steps with the real sky are in `tests/picture/sky.rs`: the sun, the moon and a bright star are where the almanac has them, by day, at dusk and at night, at both places. The moon of one hour of each month of 2021 is compared with NASA's table: the lit part, and how much the picture is like NASA's map on a ball that is turned as the table says. It is less like it with two degrees more or less in any way. The shadow of a post is on the side away from the sun and the moon, and as long as their height says to four pixels. A bright star is wider than a faint one, unless the setting makes them alike. The Milky Way is where the almanac has the middle of the galaxy, the galaxy in Andromeda is on the right side of it, and the moon hides a part of it.

Its steps with the ground are in `tests/picture/ground.rs`. A ray for each of 3,000 pixels says whether the rule that made the hills has ground there. A look straight down at the corner of four cells finds no pixel of the sky. When the camera is far from the last cell, the only thing in the picture is a cube that stands before it. With a low sun the ground is dark where that rule has a hill before the sun, and light elsewhere. A chart with known opacities shows that the textures mix as they have to, in each quarter and along both axes.

Where there is no driver at all, this program has another test in its place, and the name says so: `all_left_out_because_there_is_no_graphics_driver`.

`WGPU_ADAPTER_NAME=llvmpipe` picks a driver by a part of its name. That is a variable of Bevy.

## Open

- **The ground of a far cell just ends.** There is no far view yet.
- The parts of a cell that a plugin hides are drawn, because which bit hides which quarter is open.
- **Nobody lists this group.** `nvengine-app` gets it with the program that plays a game.
- A backend tells nothing after a frame, such as how long it took.
- The moon is a smooth ball: its mountains throw no shadows.
- The compressed formats of textures need a graphics card that has them, as those of desktops do. What happens on one without them was not tried.
- What an alpha mixes is drawn in the order of the distance of its middle, as Bevy does it.
- A picture of a window is not checked by a test, because the machines of the checks have no screen.
