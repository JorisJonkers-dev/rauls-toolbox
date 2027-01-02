# A first walk with the engine

Summary: play a made-up village in one window: people who talk, a quest, things to take, day and night, a first screen, a pause, settings and a save (`cargo run -p nvengine-app --example first_walk`).

The first program in which all parts of the engine play together. You come into Saltwell, a village whose bell is silent, and
find out why. Everything in it is made by code when it starts: the land, the houses, the people with their clothes and the way
they move, the plugin with the quest and what everybody says. No game and no file of one is needed.

The engine does not know that this village is made up. One function starts a game from a description of it: where its files are,
which plugins it has, and where the player begins. New Vegas and Fallout 3 will go through the same function.

## State

Built, as an example for whoever works on the engine. The village can be played from its first screen to the end of its quest.
What is missing for an original game is under [Limits](#limits-and-known-faults).

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-app --example first_walk
```

The first time it builds Bevy's renderer, which takes some minutes. Then a window opens with the first screen. **New game**
asks for the name of your character, and **Start** leads into the village.

| | Keyboard and mouse | Controller |
| --- | --- | --- |
| Walk | W, A, S and D | left stick |
| Run | left Shift, for as long as you hold it | press the left stick |
| Jump | Space | lower button |
| Look | mouse | right stick |
| Talk to somebody, or take a thing | E | left button |
| Go on in a conversation, use a part of a menu | Enter, or the left mouse button | lower button |
| Go to another answer or part | arrows, or the mouse | directions or left stick |
| Let whoever you look at fall down (see [falling bodies](engine-falling-bodies.md)) | K | |
| Leave a conversation, open or leave the pause | Escape | right button; Start for the pause |
| Save without a menu, load the newest save | F5, F9 | |

The mouse stays in the window while you play, and is free in every menu and when you go to another window.

What you look at from near has its name at the lower end of the screen. New tasks, what you did of them and what you took are at
the upper left for six seconds. All keys can be changed in the settings under **Controls**.

For a controller, start it with `--features controller` after `-p nvengine-app`, and for sound with `--features sound`. On Linux the
first needs the headers of libudev and the second those of ALSA. The village makes no sound yet; the menus have none either.

Words after `--` change the run:

| Words | Do |
| --- | --- |
| `--look new-vegas`, `--look fallout-3`, `--look plain` | The menus have this look. In such a run no setting is kept. |
| `--hour 19` | A new game begins at this hour, from 0 to 24, and not at nine in the morning. |
| `--pictures <folder>` | Writes pictures of a walk through the village into a folder, without a window. |
| `--falls <folder>` | Writes how a person and a hound fall down into a folder, each as a row of pictures, without a window. |
| `--measure` | Says how long a frame takes at 1920x1080, without a window: about 2.8 ms on a Radeon RX 7900 XTX with a Ryzen 7 5800X3D, of which 0.8 ms wait for the graphics card. The slowest of a hundred is 3.4 ms. |

### The way through the quest

1. Tessa Rill stands beside the bell. Ask her what is wrong with it.
2. Odo Brandt stands at a crate to the west of her. Tell him that Tessa is looking for the clapper.
3. The clapper lies on the table of the house with the open door, to the east of the bell.
4. Bring it to Tessa.

You can find the clapper first and bring it later. In the evening two people at the fire have something else to say.

## What happens

- While you are in the pause, in the settings or in a conversation, the world rests: the clock stands, nobody walks, and
  nothing falls. It is the simulation that rests, and not only the picture. A game that was saved in the pause goes on when it is
  loaded.
- **Save game** in the pause menu saves the game, and F5 does it without a menu. **Load game** shows
  [your characters and their saves](characters-and-saves.md), and **Continue** in the main menu goes on with the last one, also after the
  program was closed. **Resume** in the pause menu only leaves it. The saves and the settings
  lie in the folder `nvengine-first-walk` in the folder for temporary files, and the program names it.
- A new game begins on 1 January 2000, the day of a world to which nobody gave one. An original game begins on its own day. An
  hour of the village passes in two minutes, and the sun, the moon and the stars stand where they really stand at that hour; see
  [the real sky](engine-sky.md).
- Whoever comes near is looked at by the people of the village.
- When no graphics driver is there, the program says so and ends with exit code 1.

## Limits and known faults

- You go through walls, tables and people, and only the ground holds you. The models of the village have solid shapes, and #568 lets
  them count.
- A door that only closes a wall opens and closes now (#616): a player opens and closes it with **E** — shutting it asks for no
  key, also when it is locked — and a person opens it when he walks at it, unless his record is that of a creature with the mark
  that it cannot open doors. It does not close on anybody who lives and is switched on: who is dead or switched off does not hold
  it. A locked one is an obstacle for whoever looks for a way: the search goes round it, and where there is no way round the
  walker gives up instead of pushing at it for ever. Nothing draws it open or closed yet. What the engine has to read for that
  is the store `world.doors` (`nvsim_world::stores::doors::DOORS`), or the event `opened`
  (`nvsim_world::events::opened`) that says when one changes, and only then.
- The quests of a plugin go into the game when it begins or is loaded, and one that starts with the game runs from the start (#793):
  the quest of Saltwell runs from the first tick, and a save keeps how far it is. The wrist computer does not list quests yet.
  What a list has to read is the store `quests.progress` (`nvsim_quests::stores::progress::QUESTS`), or the rows `QuestRow`
  (`nvsim_quests::rows::quest`) that project it.
- The people of the village stand. They do not walk, and doors that lead into another room come with #568 too.
- A thing behind a wall can be meant when it is near enough.
- There is no journal and no list of what you carry.
- While a game begins or is loaded the picture stands still for a moment on [the loading screen](loading-screens.md): what makes the
  game does not let the window draw in between.
- An original game cannot be started yet. The launch plan gives its plugins, its files, its settings and
  [how people look](engine-people.md), but nothing reads the names of people from it, and nobody chooses where a new game begins.
- The hours are not those of the plugin that has a script for them, and nobody goes to bed.

## Where it lives

- The function that starts a game, and what is beside the world on the screen: [`nvengine-app`](../../engine/crates/nvengine-app/), with
  the program in `examples/first_walk/`.
- The village: [`nvengine-testkit`](../../engine/crates/nvengine-testkit/), `src/places/village.rs`.
- The people and how they move: [`nvengine-actors`](../../engine/crates/nvengine-actors/). The menus:
  [the menus of the engine](engine-menus.md).
- Tests: `engine/crates/nvengine-app/tests/walk.rs` plays the quest with the keyboard and the mouse, without a window, and
  `tests/drawn.rs` looks at pictures of it.
