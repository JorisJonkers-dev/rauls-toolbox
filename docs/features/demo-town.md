# The demo town

Summary: make Tamarisk Junction, a made-up desert town of the 1950s with its plugin, archive and views, from code alone (`cargo run -p nvdev-town -- write`).

A town to look at, walk through and measure the engine with, for whoever has no game at hand. Tamarisk Junction is a road stop on
County Road 7 with two blocks of houses along Alder Street, long left to the sun and the rain. Everything in it is made by code:
its plan, its shapes, its materials and its name. Nothing comes from a game, and nothing is made after a place, a model or a sign
of one.

It is written as the files that a game has, a plugin and an archive, so the engine opens it as it opens a game.

## State

Partly built. The plan of the town, the land, the weathers and the files are there. The houses, the streets, the poles and lamps, the
road stop, the cars and yards, and the people come as kits of their own, each in its own change; until a kit is there, its things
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

## What happens

- **The same seed gives the same bytes on every system.** So a picture of the town from today can be compared with one from
  last month.
- **What is wrong is named before anything is written**: two kits with the same numbers, two things with one editor id, a thing in
  the town that nobody makes, a shape with a hole in its numbers. Then no file is written.
- A view whose room nobody has built yet is left out, and the program says which one.
- A game in the town begins at noon on 10 May.

### A new kit

A kit is a folder below `crates/nvdev-town/src/kits/` with a `mod.rs` that has `pub fn kit() -> &'static dyn Kit`. The build finds
it, and no list names it. The words that it is written in are in `crates/nvdev-town/src/kit.rs`.

## Limits and known faults

- What people wear, their faces and their hair have no records of their own: the views name their files.
- Things that swing in the wind have no mark for it in the files yet, so nothing moves.
- The far models are for things that are seen from the other end of the town. There is no far model of the land.
- The town is no quest and no story. Nobody in it speaks.

## Where it lives

- The crate: `crates/nvdev-town/`, with its [README](../../crates/nvdev-town/README.md). `src/map/` says where everything is, `src/kits/`
  holds the kits, and `src/write/` makes the files.
- The materials: `crates/nvdev-materials/`.
- The tests: those beside the code, and `crates/nvdev-town/tests/folder.rs`, which reads every file back with the readers of the
  engine.
