# A first picture of the engine

Summary: open a window on made-up hills, a village with people and a room that the engine draws under the real sky, and fly through them (`cargo run -p nvengine-render-wgpu --example first_picture`).

A program that shows what the engine can draw so far. Everything in it is made by code when it starts: the models, their
textures, the people with their bones and clothes, the archive that holds them and the plugin with the hills, the room and the
things. No game and no file of one is needed.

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
| Left Shift | flies twelve times as fast |
| I | goes into the room, then into the house, then into the cellar, and out again |
| Right mouse button | turns the view while it is held |
| Escape | closes the window |

The keys of the clock, the place and the moon are on the page of [the real sky](engine-sky.md), and so is how to write a
picture to a file.

The hills are 17 by 17 cells, about a kilometre wide, with a dry valley through the middle, rock where it is steep, and
stones. Sand, gravel, dry grass and rock fade into each other. In the valley is a street with houses, two water towers, poles
and crates, and in the middle of it a red box that goes up and down, a blue post and a white fence with holes. The hills and
all that stands on them throw shadows, which turn with the clock. The room is an inner cell with a table and a window.
Through the window is only the sky, because the hills are in another space.

There are two more rooms with the same walls, and both have lamps:

- **The house** behaves like the outside. By day the sun comes in through the window, and at night there are only its lamps: a
  warm one over the table, one that flickers on the red box, and a blue one in the corner of the post.
- **The cellar** has the light and the fog of its own record, whatever the clock says, and nothing of the sky is seen in it. A
  spot shines from the ceiling on the red box and throws a shadow, a green lamp in the corner pulses, a small one is on the
  table, and beside the table hangs one that takes light away.

A small ball that shines by itself is where each lamp hangs, but for the one that takes light away. This writes a picture of the
house at night with three people in it, and `from=cellar` one of the cellar:

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- picture house.png las-vegas 2281-10-19 22:30 128 up=-12 wide=66 from=house people=room
```

To the west of the street is a corner whose things are turned and have a size of their own: a house that stands across, a
fence around a yard, one stone in four sizes from half a metre to eleven, a large crate with a small one on it, a pole that
fell, and a crate that leans about all three axes at once. This writes a picture of it:

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- picture turned.png las-vegas 2281-10-19 10:00 340 up=-3 from=-9,-14
```

A picture of a place on the hills goes to a file like this: 60 degrees from north over the east and 3 degrees down, from
130 metres west and 60 metres south of the street. `from=room` gives the room.

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- picture hills.png las-vegas 2281-10-19 14:00 60 up=-3 from=-130,-60
```

In the village four people stand together, five walk round the street and three run. A rule in this program says where they are;
in the game that is the simulation. `people=` puts them into the picture of a file: `stand`, `walk` and `run` are those who do
that, `all` is everybody, `plain` is everybody as they are seen without a skin, `forty` are forty in a square, and `room` are
three who stand in a room.

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- picture people.png las-vegas 2281-10-19 09:00 20 up=-4 from=-2,-14 people=all
```

To check the middle of that world without a window:

```sh
mise exec -- cargo nextest run -p nvengine-render-wgpu
```

This draws it into memory and compares where each thing is with where it has to be. Nothing is written to the disk.

## What happens

- The program first says what it draws with. When no graphics driver is there, it says so and ends with exit code 1.
- What is seen went the whole way: the plugin is read, the simulation starts, a placed reference becomes a thing in the
  scene, its model is read from the archive, and the renderer draws it.
- The ground comes from the land of each cell: its heights, the direction in which it faces, its colours, and the textures
  with how much each covers at every point. A texture can have bumps, and it shines only with the setting
  `graphics.terrain-specular`. The made-up ground has neither.
- Ground of which no plugin says with what it is covered has the default texture that the settings files of the game name, those of
  the player over the one that came with the game. When none names one, it has one plain colour, and the run log says so.
- Only the cells near the camera are drawn, with what is on them. How many is the setting `world.cells-around` on the page of
  [the settings](engine-settings.md). A cell goes one cell later than it came, so nothing flickers at a border. What is far
  away goes on in the simulation.
- A cell without a land has no ground. A land that is damaged is left out, and the start of the game names it.
- The box moves by commands to the simulation, 60 times in a second. It is drawn between its last two places, so it goes
  smoothly at any number of pictures in a second.
- A thing is turned about its place and as large as its record says. A size that is damaged is left out and the thing is as
  large as its model, and the start of the game names its record.
- What is solid has the same turn and the same size, so a body is held where the thing is drawn. That is built and tested in
  [`nvsim-physics`](../../crates/nvsim-physics/README.md#what-is-solid), and its page says from which size on a thing is too
  small or too large for it. Nobody walks in this example, and a game that runs does not make its things solid yet.
- The light and the fog of a room and each lamp come from the records of the plugin. How they are drawn is on the page of [the
  backend that draws](../../engine/crates/nvengine-render-wgpu/README.md#the-light), and how a lamp flickers on that of [what a
  place consists of](../../engine/crates/nvengine-places/README.md#the-light). While the game rests no lamp flickers.
- In a room the light around, the light from one side and all lamps are added in the numbers that the files have, as in the
  light of a weather outside, and the fog is mixed in them too, in a room and outside. So is what one sees through, such as smoke,
  mist and glass: white with an alpha of a tenth over black shows a tenth of white. That the games do so is a
  `[hypothesis]`. With `graphics.natural-shading` a side that a light only grazes is as light as in the real world.
- A lamp with a model shines from the place in the model that is made for it. So a fire in a barrel lights the ground around the
  barrel, and not only what is below its foot.
- However many lamps there are, none goes out because another one comes near. How far away lamps still give light can be set:
  `graphics.light-distance`, in metres. It is 0 as long as nobody changes it, and then every lamp does.
- Things and people have the bumps and the glow of their textures, and shine with the setting `graphics.specular`. Glass, beams
  of light and painted shadows are mixed with what is behind them as their files say. [The backend that
  draws](../../engine/crates/nvengine-render-wgpu/README.md#surfaces) says how, and what is left out.
- What one sees through is drawn from the farthest to the nearest. Of two alike things, such as leaves of one bush or panes of one
  kind, the nearer one is over the farther one in every frame. Until #806 the graphics card could swap them from frame to frame.

  [![Three pictures of sheets that lie over each other like tiles: the first has a regular pattern, and in the other two some sheets are in the wrong place, not the same ones](../pictures/order-of-mixed-things.png)](../pictures/order-of-mixed-things.png)

  600 sheets with one mesh, each a little over the one before it. On the left as they are now, beside it two frames that followed
  each other before.
- A window, a beam of light and the glow around a lamp have the light that their place says: that of a lamp, or that of the sun
  over a region. So by day the sun comes through a window, orange in the evening, and at night the moon does. In the style
  Original beams and glows are as strong as the files say. In the style Enhanced they are much weaker, so that one sees the room
  first, and nothing of them is right before the eye. `graphics.god-rays` sets how strong, and 0 takes them away.
- A sign that shines by itself is as bright from the side as from the front. Mist and glows get thinner towards their edges where
  their files ask for it. That this follows a certain flag of the file is a `[hypothesis]`.
- A model that is missing or damaged is seen as a magenta cube, and a texture as magenta and black squares.
- A person is a plain figure of two parts until the files of their body are read, and then the body with its clothes, which 18
  bones move. Nobody is missing from a frame in between. Only while the window opens can all that is drawn take a moment.
- A placed object without a model is seen as nothing. One is right in front of the camera when the program starts.

## Limits and known faults

- It needs Vulkan on Linux, DirectX 12 or Vulkan on Windows, or Metal on macOS.
- On Linux the window goes through X11, also in a Wayland session. Without a display the program stops with a message of
  the window library.
- The ground ends behind the last cell that is shown, because the made-up world has no [far land](engine-far-land.md). Nobody
  stands on the ground: the camera flies through it.
- One light from the sun or the moon, one from the whole sky, and lamps. No smooth edges and no water.
- How the light of a lamp gets less on its way, how a lamp flickers and pulses, how a fog grows and from where the light of a
  room comes is not known for the game. What is seen are the best guesses, and each is a `[hypothesis]` in the text of [rooms
  and lamps](../../specs/light/rooms-and-lamps.md). The requests `lamp-falloff`, `lamp-flicker`, `lamp-in-its-model` and
  `room-shadows` ask for them, and one for the fog is planned.
- The glow of a lamp, which its record can have beside its light, is not drawn.
- The things rest, and only the people move. Particles and animation inside a model are left out, but for textures that move
  and parts that turn to the eye. Of the textures of a thing the one for the height is not drawn. The log names once each kind
  of what the models have and the picture does not show.
- The people are made up, with a head without a face. What a person of the game has beside that is listed in [the backend that
  draws](../../engine/crates/nvengine-render-wgpu/README.md#what-a-body-of-the-game-has-and-this-leaves-out).
- The order in which the game applies the three angles of a placed object is still an open question, so a thing that is turned
  about more than one axis can lean another way than in the game. The request
  [placed-rotation-order](../../specs/observations/placed-rotation-order.md) asks for it. When somebody has measured it,
  `Turn::axes` of [`nvsim-world`](../../crates/nvsim-world/) changes, together with `turn_to_bevy` of
  [`nvengine-world`](../../engine/crates/nvengine-world/), which has to say the same for the picture.
- What the size of a placed object does in the game is not documented beyond that it makes the object larger or smaller. People
  have one in their records too, and are not drawn larger or smaller yet.

## Where it lives

- Crate: [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/), with the program in `examples/first_picture/`.
- The world is made by [`nvengine-testkit`](../../engine/crates/nvengine-testkit/), one file for each place. The tests of the
  engine use the same one.
- What it draws comes from [`nvengine-render`](../../engine/crates/nvengine-render/), and the models from
  [`nvengine-assets`](../../engine/crates/nvengine-assets/).
- Design: [docs/design/engine-side.md](../design/engine-side.md), section Rendering.
- The cells and which of them are near: [`nvsim-world`](../../crates/nvsim-world/) and
  [`nvengine-world`](../../engine/crates/nvengine-world/).
- The far land: [`nvdata-lod`](../../crates/nvdata-lod/) reads its files, [`nvsim-scenery`](../../crates/nvsim-scenery/) says
  whose far land a worldspace shows, and [`nvengine-places`](../../engine/crates/nvengine-places/README.md#the-far-land)
  follows the camera through it, and [`nvengine-wgpu-far`](../../engine/crates/nvengine-wgpu-far/) draws it.
- The lamps and the light of rooms: [`nvsim-light`](../../crates/nvsim-light/) and
  [`nvengine-places`](../../engine/crates/nvengine-places/).
- Tests: `engine/crates/nvengine-render-wgpu/tests/picture.rs` and `engine/crates/nvengine-systest/tests/ground.rs`.
