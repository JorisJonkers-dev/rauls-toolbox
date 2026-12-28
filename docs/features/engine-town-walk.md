# A walk through a written town

Summary: open a written town or the folder of a game, walk through it, go from view to view, and write pictures with their numbers (`cargo run -p nvengine-app --example town_walk -- <folder>`).

The program for whoever builds the demo town. The town is written by code into a folder: a plugin, an archive and a file with its
views. This program opens such a folder the way an original game is opened: the folder becomes a launch plan, and the plan becomes a
game. So a piece that is right here is right for the engine, and not only for a picture.

It knows nothing about the town but its folder, and it also opens a folder that somebody else wrote, and
[your own copy of a game](#a-game).

## State

Built, as an example for whoever works on the engine and on the demo town. What is not drawn yet is under
[Limits](#limits-and-known-faults).

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-app --example town_walk -- ../.synth/town
```

A window opens with the first screen, and **New game** leads into the town. You walk, look and use things as in
[the first walk](engine-first-walk.md), and three keys are new:

| Key | Does |
| --- | --- |
| Page Down, Page Up | Goes to the next view or to the one before it, and sets its hour and its weather. |
| T | Flies along all views in 90 seconds, from the one with the earliest hour to the one with the latest. T again, or a step, ends it. |

At a view you see exactly what its picture shows. As soon as you walk or look around, you see through your own eyes from
there. The keys are in the settings under **Controls**.

Words after the folder change the run:

| Words | Do |
| --- | --- |
| `--view <name>` | Begins at this view, without the first screen. |
| `--view <name> --picture <file>` | Writes the picture of this view as a PNG file and ends. |
| `--sheet <folder>` | Writes every view as `<name>.png`, and all of them on `sheet.png`. |
| `--around <piece> --sheet <folder>` | Writes one piece on a grey ground from eight sides and from near, and all of them on one sheet. With `--picture <file>` it writes the sheet alone. |
| `--numbers` | Says for every view, or for the one of `--view`, what a frame costs. |
| `--hour <0 to 24>` | The hour of the pictures of a piece, instead of 10. |
| `--size <1920x1080>` | The size of a picture or of the window. |
| `--quality <step>` | `low`, `medium`, `high` or `ultra`: the presets of [the graphics](graphics.md). A picture has `ultra` without it, and everything else `high`. |
| `--style <name>` | `original` or `enhanced`, which it is without the word. |
| `--set <name>=<value>` | Changes one setting after that, such as `graphics.auto-exposure=false`. The word can come again. |

### A piece

A piece is the name of its file below `meshes`, such as `houses/wall_2_window_worn`. Without its state it is every state that there
is, and a part of a name is every piece that has it: `--around poles/` writes all of a kit. Far models come only when the
name has `_far`.

The grey ground has a line for every metre, and the rod beside the piece is two metres high with a band for each quarter. The front
of the piece looks to the south, and at ten in the morning the sun comes from the side. The program also says how many
triangles the piece has, how wide and deep it is, and from where to where it reaches above the ground, so a foot that hangs in the
air has a number.

### The numbers

`--numbers` writes a table for 2560x1440 and one for 1920x1080, or one for `--size`. A row has the time of a frame, that of the slowest
of a hundred, how long the program waits for the graphics card, the triangles and the objects that the camera sees, and the memory
of the textures. The last row has the most that the plan of the town allows, and below the table it says
which view needs more.

## A game

The program also opens your own copy of New Vegas or Fallout 3, of which it only reads. It finds places in it by counting, so it
knows no name of any: the marks of the map with the most things around them, and the rooms with the most things.

```sh
mise exec -- cargo run --release -p nvengine-app --example town_walk -- --game "<folder of New Vegas>" --sheet "<folder for the pictures>"
mise exec -- cargo run --release -p nvengine-app --example town_walk -- --game "<folder of Fallout 3>" --sheet "<folder for the pictures>"
```

Without `--sheet` or `--picture` a window opens at the first place, and Page Down goes on to the next one.

| Words | Do |
| --- | --- |
| `--game <folder>` | The folder of the game, or its data folder. This word is the first one. |
| `--mods <folder>` | Puts the folder of a mod over the game. The word can come again, and the last folder wins. |
| `--tour <number>` | So many places, instead of 10. |
| `--at <id> <x> <y> <z>` | This place, with the eyes there: the number of the worldspace or the room as tools write it, such as `0000003C`, and the place in the units of the game. |
| `--look <degrees>` | Where to look from there, clockwise from the north. Without it: where there is most to be seen. |
| `--up <degrees>` | How far up to look there, such as `60` for the sun at noon. Less than 0 is down. |
| `--weather <id>` | The weather there, by the number of its record, instead of the one that the game chooses. |
| `--what <x>,<y>` | Says which things are in this pixel of the first picture, the nearest first, with the part of the model and how far they are. |
| `--kinds` | Leaves out everything with one way to look, such as a mixture or a light of its own, one after the other, and says how much of the picture changes. So a kind that is drawn wrong is found. |

`--hour`, `--size`, `--quality`, `--style` and `--set` work here too. The places of a tour have six hours in turn, four by day, one at a
low sun and one at night.

The folder then has one picture for each place and beside it a text with the same name: where it is, how high the sun is, which weather
counts and which colours the place has, what stands there and what of it is not shown, how much of the picture is black, white or
magenta, its brightness, the time of a frame and the memory. A picture in which something looks wrong, such as much white or magenta, is marked in its text. `files.txt`
has the files that could not be used, and `index.html` shows the pictures one by one with their texts, with the arrow keys.

**These pictures are made from the files of the game. Keep them for yourself**: they belong into no repository, no issue and no
pull request ([LEGAL.md](../../LEGAL.md#the-copyright-rules)).

A place is one where somebody can stand: something is under the feet and nothing over the head, nothing solid in the middle of the view
is nearer than four metres, and outside a third of the view is the sky or farther than twenty metres.

## The file of the views

`views.json` beside the plugin. No game has such a file; without it the program says so, begins in the middle of the first
worldspace, and only the walk is there. Places are in metres with X to the east, Y up and Z to the south, and heights are those of the
world. Ids are the numbers of records in the first plugin.

| Field | Holds |
| --- | --- |
| `version`, `name` | 1, and what the place is called |
| `plugins`, `archives` | Their names in the order of loading. Of two archives with the same file the first one counts. Without them it is every one in the folder. |
| `begins` | Who the player is, where he stands at first and where he looks |
| `weathers` | The record of each weather that a view can name |
| `views` | For each: its name, what it shows, its worldspace or room, the place of the camera and of what it looks at, the hour and the weather |
| `people` | The files of people whose records do not say [how they look](engine-people.md) |

## What happens

- A picture of a town is the same each time, to the byte: nothing is timed, frames are counted, and the world stands still while files
  are loaded. Two graphics cards give two pictures, so compare only what one machine wrote. For a game see [the limits](#limits-and-known-faults).
- To go to a view, the body of the player leaves the world and a new one comes at the view. What you carry stays with the old one.
- The keys do nothing while the loading screen of a place is there.
- The flight waits while the game does, such as in the pause. Into a room and out of it there is a cut.
- What you save and choose lies in the folder `nvengine-town-walk` in the folder for temporary files, and the program names it.
- When no graphics driver is there, or the folder cannot be played, the program says why and ends with exit code 1.
- The plugins of a game come in the order main file, add-ons, others by name, and each after those that it builds on. The archives
  come in the order of the settings of the game and of the plugins. The lists of a mod manager are not read.

## Limits and known faults

- The weather of a view is on in the game, but the engine draws only its light, its fog, its clouds, its
  colours of the picture, its rain, its snow and its lightning: no haze and no dust. Those come with the packages of [the graphics](../design/graphics.md).
- The colours of a game are those of its files, by [a formula that is a guess](../design/original-places.md). `--set
  graphics.colour-filter=0` shows a place without its tint.
- Surfaces shine only in the enhanced look, or with `graphics.specular` and `graphics.terrain-specular`. None of them mirrors what is
  around it yet, so metal and glass look duller than they were made.
- The numbers hold no memory but that of the textures, and the triangles are those of the picture without those of the shadows.
- The camera of the flight knows no walls. It rises over the roofs between two views and can go through a canopy or a wire.
- [People](engine-people.md) have their faces and their clothes, and they stand where they are. Creatures are plain figures of two
  parts (#759).
- A picture of a game is not always the same to the byte. In two rounds through ten places of each game, 17 of 20 were. The others
  differed in at most 0.7 % of their pixels, by at most 19 of 255. The first place of a run, made twice, differed in 1.3 %. Why is not
  known yet.
- The place where a player begins gives no view in either game, so the tour begins at a mark of the map.

## Where it lives

- The program: [`nvengine-app`](../../engine/crates/nvengine-app/), in `examples/town_walk/`, with its tests, which make a town of two
  boards.
- The free camera: [`nvengine-actors`](../../engine/crates/nvengine-actors/).
- The demo town is made by `nvdev-town`, after its plan (`docs/design/demo-town.md`).
