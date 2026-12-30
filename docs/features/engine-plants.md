# Grass and trees in the engine

Summary: grass grows where the files of the game say it, gusts of wind run through it, and trees sway.

Meadows have grass of many kinds, flowers and trees. Each blade bends from its root, and a gust goes through the grass as a wave. With a
low sun the light shines through the blades. Grass gets thinner with the distance and ends without a line.

[![A meadow with yellow and green trees against the low sun, with light in the blades of the grass](../pictures/meadow.jpg)](../pictures/meadow.jpg)

## State

Partly built. The engine reads the grass and the trees of your game files, finds out where each tuft stands, and draws them, in every program
that plays a game with it. The weather says how strong the wind is. Missing: trees grown from their own files, so near the player a tree
still is a flat picture.

## How to use it

Grass and trees are there as soon as a game is played with the engine. To see them without a game, in a checkout, with a graphics card, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-wgpu-plants --example meadow -- <folder>
```

It writes two pictures into the folder: noon, and a low sun. Words after the folder change what is drawn:

```sh
mise exec -- cargo run -p nvengine-wgpu-plants --example meadow -- pictures view=sunset wind=0.9 seconds=2 graphics.grass-distance=150 to=storm
```

A word that it does not know shows the list of all.

In a program of the engine there are three [settings](engine-settings.md) on the page for graphics:

| Setting | Values | Default |
| --- | --- | --- |
| `graphics.grass-distance`, "Grass distance": how far away grass is seen | 0 to 300 metres. With 0 there is no grass | that of the graphics preset |
| `graphics.grass-density`, "Grass density": how much grass grows | 0 to 200 percent of what the files say. With 0 there is no grass | that of the graphics preset |
| `graphics.foliage-quality`, "Foliage quality": how fine grass and leaves are drawn | `low`; `high`, where the sun shines through them and grass is darker at the ground | that of the graphics preset |

What the presets give, with the graphics styles [Original and Enhanced](graphics.md):

| Style | Low | Medium | High | Ultra |
| --- | --- | --- | --- | --- |
| Original | 30 m, 50 percent | 50 m, 100 percent | 70 m, 100 percent | 90 m, 100 percent |
| Enhanced | 45 m, 60 percent | 70 m, 100 percent | 100 m, 100 percent | 180 m, 160 percent |

The foliage quality is `high` with Enhanced from Medium on, and `low` everywhere else.

What you choose by hand stays, with both styles. A new value counts at once.

### What it costs

Measured on a Radeon RX 7900 XTX with the two pictures of the example, 1600x900:

| Style and preset | Plants | Grass and trees | Shadows of the trees |
| --- | --- | --- | --- |
| Original, Low | 9,205 to 13,524 | 0.04 ms | 0.02 to 0.05 ms |
| Original, Medium | 41,787 to 47,070 | 0.08 to 0.09 ms | 0.02 to 0.04 ms |
| Original, High | 64,338 to 64,504 | 0.10 to 0.11 ms | 0.03 to 0.06 ms |
| Original, Ultra | 74,871 to 78,934 | 0.11 to 0.13 ms | 0.04 to 0.07 ms |
| Enhanced, Low | 16,553 to 22,591 | 0.05 to 0.06 ms | 0.01 to 0.05 ms |
| Enhanced, Medium | 64,338 to 64,504 | 0.11 to 0.12 ms | 0.02 to 0.03 ms |
| Enhanced, High | 84,837 to 97,490 | 0.13 to 0.27 ms | 0.06 ms |
| Enhanced, Ultra | 343,933 to 377,610 | 0.26 to 0.52 ms | 0.06 to 0.09 ms |

Every time is what the picture takes more than the same one without plants, at the highest clock of the card: the shortest of 12 rounds. `bench=5` after the folder measures all
steps on your card, five rounds.

## What happens

- **The same place has the same grass**, on every computer and after every load. Nothing of it is in a save.
- **Grass follows the files**: the texture of the land, how steep it is, and how far away water is. A mod that adds grass to a texture or
  brings its own models and pictures is used like the game's own files.
- **The wind is that of the weather.** Without wind everything stands still, and while the game is paused too.
- **Grass changes nothing in the game.** Whether somebody sees you in it has nothing to do with these settings.

## Limits and known faults

- A tree is two crossed pictures, the one that the game has of the whole tree. A tree whose picture no file has is left out and named in the
  run log. Trees grown from their own files come later.
- A tree record of a mod that names a plain model is not drawn yet. In both games every tree record names a tree file.
- Without anti-aliasing the edges of blades crawl while you walk. MSAA makes them smooth.
- Grass throws no shadow, and it does not bend under a foot.
- The bushes of the games have a dark brown picture and dark brown leaves, so they are dark beside yellow grass.
- The most common bush of Fallout 3 looks speckled from close by. That is its picture: 256 points wide, with black in nearly half of its
  leaves. The game has no finer one of it.
- The way grass is spread was not compared with the game yet. What the fields of the files mean is known, and how the game chooses the spots
  is not.

## Where it lives

- Crate: [`nvengine-wgpu-plants`](../../engine/crates/nvengine-wgpu-plants/), with how each part is worked out, and the wind for others to use.
- Where grass grows: [`nvsim-scenery`](../../crates/nvsim-scenery/), and which cells have it now:
  [`nvengine-places`](../../engine/crates/nvengine-places/).
- Design: [original-places.md](../design/original-places.md) for the plants of the files, [graphics.md](../design/graphics.md) for the
  rest.
- The rows that the progress counts: `catalogue/nvengine/rendering/land.toml`.
- Tests: `engine/crates/nvengine-wgpu-plants/tests/drawn.rs` draws small meadows and compares them.
