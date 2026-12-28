# Water in the engine

Summary: lakes and rivers move, are clear at the shore, and mirror the sky, the hills and the houses.

The water of a place has waves, and its colour goes from light at the shore to dark where it is deep. The sun and the moon glitter on
it. It shows the sky, and if you want also the land, the buildings and the people that stand at it. Under water the view is short and
has the colour of the water.

[![The sun goes down behind hills, and a lake shows its light, the hills and the houses of a village](../pictures/water-at-sunset.jpg)](../pictures/water-at-sunset.jpg)

## State

Partly built. The engine draws the level water of a place, near by and far away, and takes it [from your game
files](engine-water-of-the-files.md). Every program that plays a game with the engine has it. An original game cannot be played with
it yet, so an example with a made-up village shows it.

## How to use it

In a checkout, with a graphics card, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-wgpu-water --example lake -- <folder>
```

It writes three pictures into the folder: noon, sunset and moonlight. No game is needed. Words after the folder change what is drawn:

```sh
mise exec -- cargo run -p nvengine-wgpu-water --example lake -- pictures view=sunset at=16:10 graphics.water-reflections=sky-only to=evening
```

A word that it does not know shows the list of all.

In a program of the engine there are two [settings](engine-settings.md) on the page for graphics:

| Setting | Values | Default |
| --- | --- | --- |
| `graphics.water-reflections`, "Water reflections": what you see in the water | `sky-only`, `land-and-buildings`, `everything`, which has people and creatures too | `sky-only` |
| `graphics.water-quality`, "Water quality": how fine the water and its reflections are | `low`, `medium`, `high`, `ultra` | that of the graphics preset |

The graphics style [Enhanced](graphics.md) switches the reflections on: land and buildings with the preset Low, and everything with
Medium, High and Ultra. What you choose by hand stays, with both styles. A new value counts at once.

| Water quality | Reflections | The ground in the water |
| --- | --- | --- |
| `low` | a little soft | seen straight through |
| `medium` | finer | bent by the water, and it moves with the waves |
| `high` | finer again | the same, more exact |
| `ultra` | as fine as the picture itself | the same, most exact |

### What it costs

Measured on a Radeon RX 7900 XTX with the three pictures of the example, 1600x900:

| Water quality | Reflections of land and buildings, or of everything | The surface |
| --- | --- | --- |
| `low` | 0.20 to 0.23 ms | not measured by itself |
| `medium` | 0.25 to 0.27 ms | 0.17 to 0.19 ms |
| `high` | 0.30 to 0.33 ms | 0.19 to 0.22 ms |
| `ultra` | 0.32 to 0.41 ms | 0.21 to 0.24 ms |

A card with so little to do works slower than it can, so the times of one step differ. The people of the village cost less than that
difference. A place with more in it costs more, because the reflections are the place drawn a second time: with `ultra` at 1920x1080
about 0.5 ms at a wide river before a ruined town, and 0.8 to 1.0 ms in a flooded street of it, as the clock of the card goes.
`bench=6` after the folder measures all steps on your card.

## What happens

- **Where you see no water there are no reflections to draw**, so they cost next to nothing. Water behind a house or a hill counts as
  not seen. The same holds under water, and with `sky-only`. After ten seconds without water the reflections need a third of a second
  to come back, and the water shows the sky until then.
- **One water at a time** mirrors what stands at it: the one that takes most of the picture. Water at another height shows the sky.
- **By day the sun falls apart into single waves.** Only near its image is the water white, also when you look down on a lake.
- **The waves do not repeat**, also when you look over a whole lake from a hill.
- **The sun shines on the water where it is seen from there.** A hill or a house before it takes its path away. For what is farther than
  the shadows go this needs the reflections of the land, so with `sky-only` a low sun shines through a far mountain.
- **The waves go by the clock of the place**, so they stand still while the game is paused.
- **The colours, the waves and the fog under water** are those that the files of the game or of a mod give to that kind of water.
- **Water changes nothing in the game.** How deep it is, and who swims, has nothing to do with these settings.

## Limits and known faults

- With a render scale below 100 percent the ground in the water is not bent, whatever the quality is.
- Reflections end where the picture that they come from ends. A wave that turns the light farther to the side shows the sky.
- No rings around somebody who wades or where rain falls, no foam, and no moving light on the ground below.
- Pools and falling water that an author placed as a model are not drawn yet.
- The surface itself is flat. The waves turn the light, and a boat would not go up and down on them.

## Where it lives

- Crate: [`nvengine-wgpu-water`](../../engine/crates/nvengine-wgpu-water/), with how each part is worked out.
- Design: [original-places.md](../design/original-places.md) for the water of the files, [graphics.md](../design/graphics.md) for the
  rest.
- The rows that the progress counts: `catalogue/nvengine/rendering/water.toml`.
- Tests: `engine/crates/nvengine-wgpu-water/tests/drawn.rs` draws small lakes and compares them with colours and places that are
  worked out by hand.
