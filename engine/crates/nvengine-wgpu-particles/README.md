<!-- SPDX-License-Identifier: GPL-3.0-only -->

# nvengine-wgpu-particles

Fire, smoke, steam, sparks and dust, drawn by the graphics card. It is a [part](../nvengine-wgpu-seam/README.md#a-part) of the backend that draws: it reads the emitters of the [`Scene`](../nvengine-render) and nothing else of the engine. Which particles there are and where is worked out by [nvengine-particles](../nvengine-particles).

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md#particles-and-textures-that-move).

| Item | Is |
| --- | --- |
| `ParticlesPlugins` | The one plugin group of this crate. It comes after the plugins that draw, which bring the seam with them |
| `Drawn` | How many particles there were in the last frame, and how many emitters wait for their file |
| `Effects` | The systems of a model, made ready. `Effects::of` makes them out of what code made, and `AssetLoader::put` gives them a path, so an emitter without a file has them |
| `PARTICLE_DENSITY`, `SOFT_PARTICLES` | The settings |

## The settings

`graphics.particle-density`, on the page "Particle density", goes with the step of quality of the whole picture, in both looks: the original game has particles too.

| Value | Of what the files ask for | At most in the picture |
| --- | --- | --- |
| `low` | 40 percent | 2,500 particles |
| `medium` | 70 percent | 5,000 |
| `high` | all | 10,000 |
| `ultra` | all | 20,000 |

There are three limits, and each one takes particles away evenly, so a fire has fewer flames and never half of a shape:

- a system has at most as many as its file says;
- all addon nodes with one number have together at most as many as their record says;
- the whole picture has at most as many as the step allows. When all that is seen asks for more, each gets the same share.

A smaller share has some of the particles of a larger one, each at the same place. So a change of the step takes some away and moves none.

`graphics.soft-particles`, "Soft particles", is an addition: on in the enhanced look at every step of quality, and off in the original one, because smoke in the games ends in a hard line where something goes through it. With it what hides behind it by its alpha gets thinner, the nearer the wall or the ground is: over half its width, and over half a metre at most. What is behind a pixel says the picture of depths, which the camera has while the option is on. The same option counts for the mist, the smoke and the dust of models that are no particles: [the backend that draws](../nvengine-render-wgpu#surfaces) knows them.

## What it costs

Measured on a Radeon RX 7900 XTX with the camp fire of the example, 1600x900, while other programs kept the processor busy:

| Particle density | Particles | Graphics card | Main thread |
| --- | --- | --- | --- |
| `low` | 320 | 0.02 ms | 0.05 ms |
| `medium` | 560 | 0.02 ms | 0.07 ms |
| `high` | 790 | 0.03 ms | 0.10 ms |
| `ultra` | 790 | 0.03 ms | 0.10 ms |
| 78 camp fires at once | 10,100 | 0.57 ms | 0.73 ms |

The design has 0.4 ms of the graphics card for 10,000 particles, so a full picture is over it. Where that time goes is not measured yet.

## How they are drawn

**One buffer.** Each particle is 64 bytes: its place, its size, its colour, its picture in the texture, its angle and its trail. All particles of the picture are in one buffer of the graphics card, and all systems of one kind and one texture share a material. A mesh has only numbers: which corner of which particle this is. The shader makes a square of it that faces the camera, also one that looks for a mirror. A strip is a square along its trail.

**How it gets into the picture** is said by the alpha property of the file. It names what the particle and what is behind it are multiplied with before they are added, and both go to the graphics card as they are, as those of every other surface do:

| What is behind | It is |
| --- | --- |
| stays as it is | added to the light: fire and sparks. The fog hides its light and brings none of its own |
| loses as much as the particle has | mixed with it: smoke and dust |
| is multiplied with the colour | a filter, as dark glass is |
| goes away, or the file does not mix | hidden: a leaf or a splinter that is cut out |

Where the alpha is below the smallest one of the file, nothing is drawn. The alpha of the material counts for all particles of a system, also when it changes with the time.

What the numbers mean is `[documented]` in [particles.md](../../../specs/nif/particles.md) and [surfaces.md](../../../specs/nif/surfaces.md). The numbers of a screen are mixed, and not light, in every place of a game: [the seam](../nvengine-wgpu-seam#what-one-can-see-through) says how. That the games do so is a `[hypothesis]`.

**What comes first.** Particles that are mixed are sorted, the farthest one first. Systems are sorted by the place of their model, and those of one model by their order in the file: `[hypothesis]`.

**Light.** A system whose shader takes light has the sun, the shadows, the lamps, the light around and the fog of every other thing. A square has no side of its own, so light falls on it as on something round. All others shine by themselves.

**Out of sight.** Only a system whose box is before the camera is worked out, or one that another camera saw in the last frame. The box has all places where its particles can be at any age. It is found once, when the file is read, by looking at some hundred particles, and the wind makes it longer. So whether a system is seen, and how many particles each one gets, follows from the emitters that are there, the camera, the wind and the time, and not from what came first or was seen before. Nothing is missed out of sight, because the particles hang on the age alone. A model that does not stand upright has a larger box, because what falls in the world falls another way in it. The same goes for a system whose particles are all smaller than a pixel in a picture of 2,160 lines: drips that fall 300 metres away take nothing from the fire before the player.

**Wind.** The strongest wind blows with 12 metres in a second: `[hypothesis]`. What was there before anybody looked has burned for two minutes already.

## What is missing

- Particles that are models of their own are read and not drawn.
- A texture that moves is read and not used for particles.
- Rain, snow and explosions are other tickets.
- Water leaves no depth, so smoke has a hard edge there also with soft particles.
- A particle goes along with the thing that made it.
- Only the sequence that a model plays by itself has particles: the dust of a door comes when doors move.

## Tests

`tests/drawn.rs` draws effects of plain numbers into memory at fixed ages: how large a particle is, that a near one hides a far one, that light is added, the light and the fog of the place in numbers worked out by hand, the length of a trail, that the same time has the same picture, and that nothing is worked out behind the camera. `tests/by_night.rs` puts a flame, the glass of a lamp, a wall in the light of a lamp and a faint beam into a night without colour, as the image space of a game makes it. With `graphics.lights-keep-colour` the flame and the glass have their own hue to two degrees, also in a room with a warm tint and more contrast, the beam changes by at most 3 of 255, and no other pixel changes. Where there is no graphics driver, each has one test whose name says so.

## The example

```sh
mise exec -- cargo run -p nvengine-wgpu-particles --example camp_fire -- <folder>
```

draws a camp fire beside the made-up village and the dust in the light of a window. Everything comes out of files that code makes: the fire is a model of its own, and the smoke of a chimney is an addon node. `bench=6` after the folder measures the steps.
