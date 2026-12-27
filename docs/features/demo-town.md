# The demo town

Summary: make Tamarisk Junction, a made-up desert town of the 1950s with its plugin, archive and views, from code alone (`cargo run -p nvdev-town -- write`).

A town to look at, walk through and measure the engine with, for whoever has no game at hand. Tamarisk Junction is a road stop on
County Road 7 with two blocks of houses along Alder Street, long left to the sun and the rain. Everything in it is made by code:
its plan, its shapes, its materials and its name. Nothing comes from a game, and nothing is made after a place, a model or a sign
of one.

It is written as the files that a game has, a plugin and an archive, so the engine opens it as it opens a game.

## State

Partly built. The plan of the town, the land, the weathers, the files, the houses, the streets, the poles with their wires and lamps, the
road stop, and the cars, yards and furniture are there. The people come as a kit of their own; until it is there, nobody is in the
town and nothing else changes.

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

### The road stop

- **Dot's Diner**, a long low building of ribbed steel with round corners of glass blocks. It can be entered: a counter with stools,
  booths, and a pass to the kitchen.
- **Pallas Gasoline**, a filling station with an office, two bays with a pit in one, and a canopy over two pumps.
- Signs of glass tubes on pylons and roofs, two billboards, the water tower with the name of the town, and a shelter where the bus stopped.

A tube or a lamp that burns also gives light, and one on a broken piece is dark.

### Cars, yards and rooms

Four bodies of cars lie on flat tyres, on their axles or burnt out, thirteen in all. Fences, mailboxes, washing, swings, drums and
sheds stand in the yards, and what a family left is a list for each lot. The three houses that can be entered have furniture. Between
them lie rubble, drifts of sand, paper, tins and dry plants, more of them where a lot is ruined.

### A new kit

A kit is a folder below `crates/nvdev-town/src/kits/` with a `mod.rs` that has `pub fn kit() -> &'static dyn Kit`. The build finds
it, and no list names it. The words that it is written in are in `crates/nvdev-town/src/kit.rs`.

## Limits and known faults

- A house costs more than the plan of the town gives it: from 38,000 to 54,000 triangles and not 18,000. The engine does not
  draw far models yet, so a view over the whole town draws every house as if one stood before it: 4,080 things, twice the limit.
- The road stop has up to a fifth more things to draw in a view than the plan gives it, and a car up to 16,000 triangles and not 12,000.
- The weathers are in the files, and [the sky of the engine](engine-sky.md) does not read them yet: each view has a clear sky, also
  those in dust and in rain.
- What people wear, their faces and their hair have no records of their own: the views name their files.
- Nothing moves in the wind. The kits say of washing, wires and hanging lamps how they swing, and `write` makes no
  [file with marks](wind-marks.md) of it yet, because it is not settled where such a file lies.
- The far models are for things that are seen from the other end of the town. There is no far model of the land.
- The town is no quest and no story. Nobody in it speaks.

## Where it lives

- The crate: `crates/nvdev-town/`, with its [README](../../crates/nvdev-town/README.md). `src/map/` says where everything is, `src/kits/`
  holds the kits, and `src/write/` makes the files.
- The materials: `crates/nvdev-materials/`.
- The tests: those beside the code, and `crates/nvdev-town/tests/folder.rs`, which reads every file back with the readers of the
  engine.
