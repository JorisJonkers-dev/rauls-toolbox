# The demo town

Summary: make Tamarisk Junction, a made-up desert town of the 1950s with its plugin, archive and views, from code alone (`cargo run -p nvdev-town -- write`).

A town to look at, walk through and measure the engine with, for whoever has no game at hand. Tamarisk Junction is a road stop on
County Road 7 with two blocks of houses along Alder Street, long left to the sun and the rain. Everything in it is made by code:
its plan, its shapes, its materials and its name. Nothing comes from a game, and nothing is made after a place, a model or a sign
of one.

It is written as the files that a game has, a plugin and an archive, so the engine opens it as it opens a game.

## State

Partly built. The plan of the town, the land, the weathers, the files, the houses and the people with their clothes are there. The
streets, the poles and lamps, the road stop, and the cars and yards come as kits of their own, each in its own change; until a kit is there, its things
are missing from the town and nothing else changes.

## How to use it

In a checkout:

```sh
mise exec -- cargo run -p nvdev-town -- write
```

That writes three files into `.synth/town/`, which Git does not see:

| File | Holds |
| --- | --- |
| `Town.esm` | The world with its land, cells and weathers, every kind of thing, where each one stands, the rooms, and the people |
| `Town.bsa` | The models, those that are seen from afar, and the pictures of the materials |
| `views.json` | Twelve views to look at: where the eye is, what it looks at, the hour and the weather |

Open the folder with the example `town_walk` of `nvengine-app` to walk through it.

| Words after `write` | Do |
| --- | --- |
| a folder | Writes there. It is made when it is not there. |
| `--kit <name>` | Only this kit. It can be given more than once. |
| `--pixels <number>` | The longer side of each picture: a power of 2 from 16 to 4096, 1024 without the word. Fewer pixels are faster to make. |
| `--seed <number>` | Another number makes another town with the same plan: other boards are missing and other walls are stained. |

### The people need one more step

Their bodies and faces are worked out from a free model of a human (MakeHuman's base mesh, CC0 1.0), which is not in this
repository. Bring it once, 10 MB, before the town is written:

```sh
mise exec -- cargo run -p nvdev-town -- fetch
```

It goes to `.synth/sources/`, and each file is checked against its digest. This is the only command here that reaches the net. Without
it the people are round stand-ins with the same names and clothes, and `write` says so.

## What happens

- **The same seed gives the same bytes on every system.** So a picture of the town from today can be compared with one from
  last month.
- **What is wrong is named before anything is written**: two kits with the same numbers, two things with one editor id, a thing in
  the town that nobody makes, a shape with a hole in its numbers. Then no file is written.
- A view whose room nobody has built yet is left out, and the program says which one.
- A game in the town begins at noon on 10 May.

### The houses

Thirteen houses stand along Alder Street, on both sides of Second Street, and three of them can be entered: those on the lots 5,
10 and 14. Of a fourteenth only the footing and the chimney are left. They follow three plans of the 1950s:

- a small one with one storey, its gable to the street and a porch over half of its front;
- a wider one with one storey, a low roof and a porch along the whole front;
- one with two storeys and a small porch before the door.

Each is built of about a hundred pieces on a grid of four feet: walls and windows, corners, gables, roofs, gutters, chimneys,
porches, steps, doors, and what people hung on them. Inside there are papered walls, a kitchen with tiles, ceilings and floors.

A house has one of four states, and each side can have its own:

| State | How it looks |
| --- | --- |
| Kept | Faded paint, whole windows |
| Worn | Paint that peels, a board that hangs, a broken pane, a stain below a window |
| Broken | Boards are gone, windows are nailed shut, plaster has come down to the laths |
| Ruined | One sees through the walls, and part of the roof lies on the ground |

The south block is kept or worn, and the north block is broken or ruined.

### The people

Twelve people live here, six women and six men from 27 to 72 years. All of them are invented. Each has a face of numbers, as an editor
would give it, hair, eyes, hands with fingers, something to do, and an outfit that nobody else wears. Clothes are cut and sewn for
three weights of a body and both sexes, hang by their own weight, and are kept, worn or ruined, as the houses are.

### A new kit

A kit is a folder below `crates/nvdev-town/src/kits/` with a `mod.rs` that has `pub fn kit() -> &'static dyn Kit`. The build finds
it, and no list names it. The words that it is written in are in `crates/nvdev-town/src/kit.rs`.

## Limits and known faults

- A house costs more than the plan of the town gives it: from 38,000 to 54,000 triangles and not 18,000. The engine does not
  draw far models yet, so a view over the whole town draws every house as if one stood before it: 4,080 things, twice the limit.
- The rooms are empty. Furniture comes with the kit of the cars and yards.
- The weathers are in the files, and [the sky of the engine](engine-sky.md) does not read them yet: each view has a clear sky, also
  those in dust and in rain.
- The engine does not follow the records of people yet, from a person to face, hair and clothes: the views name their files.
- People have no far model, so each costs up to 25,000 triangles from any distance. A skirt goes with the legs and does not swing.
- Things that swing in the wind have no mark for it in the files yet, so nothing moves.
- The far models are for things that are seen from the other end of the town. There is no far model of the land.
- The town is no quest and no story. Nobody in it speaks.

## Where it lives

- The crate: `crates/nvdev-town/`, with its [README](../../crates/nvdev-town/README.md). `src/map/` says where everything is, `src/kits/`
  holds the kits, and `src/write/` makes the files.
- The materials: `crates/nvdev-materials/`.
- The tests: those beside the code, and `crates/nvdev-town/tests/folder.rs`, which reads every file back with the readers of the
  engine.
