# The real sky

Summary: the engine shows the sun, the moon, the planets and the stars where they really stand at a date and a place, such as Las Vegas in October 2281.

The sky is worked out for a date, a time and a place on Earth: how high the sun is, how much of the moon is lit and which way
it leans, and which stars are up. The moon has the face that NASA photographed. The places are the two cities of the games.

## State

Partly built. The engine draws the sky, and an example shows it with a clock that you can turn. Missing: a program that
plays a game with it, and the date of that game. Until then the sky is seen in the example only.

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture
```

A window opens on [a small made-up world](engine-first-picture.md) on 19 October 2281 at 13:00 in Las Vegas. The place, the
date, the time and the phase of the moon are in the corner. A minute goes by in every second.

| Key | Does |
| --- | --- |
| Space | stops the clock, and lets it run again |
| Left, Right | an hour back or on |
| Down, Up | a day back or on |
| P | goes to the other place |
| M | looks at the moon through a lens, and back |
| R | shows the plain sky, and the real one again |

Words after `--` write a picture to a file and open no window:

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- picture night.png washington 2277-08-19 22:54 moon
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- map stars.png las-vegas 2281-10-19 22:00
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- moons year.png 2281
```

- `picture` is the world under the sky, seen towards the `sun`, the `moon` or a side in degrees from north. When the moon is up,
  a corner shows it through a lens.
- `map` is the whole sky, with the horizon as a circle and the names of what is bright. North is at the top and **east is on
  the left**, as for somebody who lies on the ground and looks up.
- `moons` is the moon on each day of a year.

In a program of the engine there are two [settings](engine-settings.md):

| Setting | Values | Default |
| --- | --- | --- |
| `sky.real`: whether the sky is the real one | on, off | off |
| `sky.place`: from where it is seen | `las-vegas`, `washington` | `las-vegas` |

## What happens

- **The time is the standard time of the place**, the whole year. There is no summer time.
- **Sun and moon are as large as they are**, half a degree. That is smaller than most games draw them.
- **The light on the ground comes from the sun, and at night from the moon** when it is up. Low light is red.
- **Stars come out in the order of their brightness** as the sun goes down, and the full moon hides the faint ones. Nothing is
  seen through the dark side of the moon, which has a faint light of its own around a new moon.
- **How bright a night is, is a choice of this engine**, so that the ground can be seen. So are all colours.
- **The setting starts off**, because the original game has another sky. With it off, the picture is what it was.
- Nothing in the game changes. The sky is only looked at.

## NASA's part in it

The map of the moon is from the [CGI Moon Kit](https://science.nasa.gov/svs/cgi-moon-kit). Credit: **NASA's Scientific
Visualization Studio** (visualizer Ernie Wright, scientist Noah Petro). It is in the repository as NASA publishes it, with its
[notice](../../notices/nasa-svs/NOTICE.md). NASA has nothing to do with this project and does not support it.

The moon was compared with NASA's [Moon Phase and Libration, 2021](https://svs.gsfc.nasa.gov/4874), for one hour of each month
of that year. The lit part, the lean and the side that is seen agree.

## Limits and known faults

- **What the original game does is left out**: when its sun rises and sets, its moon and its stars, its climates and its weather. The
  files of its sky are not read.
- No clouds, no weather, no Milky Way, and no eclipses: the moon goes in front of the sun, but the day does not get dark.
- The moon is a smooth ball. Its mountains throw no shadows, which NASA's pictures show where day and night meet.
- Below the horizon there is no ground yet, and the sky just gets darker.
- A star is a point. It does not twinkle, and all stars are equally wide.

## Where it lives

- Crates: [`nvengine-sky`](../../engine/crates/nvengine-sky/) (brightness, colours, settings),
  [`nvsim-almanac`](../../crates/nvsim-almanac/) (where everything is) and
  [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/) (the drawing and the example).
- Why: [ADR 0059](../adr/0059-the-sky-is-the-real-one.md).
- Tests: `engine/crates/nvengine-render-wgpu/tests/picture/sky.rs` finds the sun, the moon and a bright star in the picture,
  and compares the moon with NASA's table.
