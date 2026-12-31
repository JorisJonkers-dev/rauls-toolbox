# nvengine-app

The plugin wiring of the engine, the one function that starts a game with it, and the start of its run log.

Each engine crate exports one plugin group. `EnginePlugins` lists the groups, so adding a feature never edits a long wiring file.

## A game

`play(Play, Option<Target>)` makes the program in which a game is played. A `Play` says everything that is of one game: where its files are, what makes its simulation, where and as whom a new game begins, what people and things are called, and where the settings and the saves lie. `Play::of_plan` makes one from the launch plan of an original game, and the example `first_walk` makes one from a made-up village. Nothing behind `play` knows which of them it was. Without a target nothing is drawn and everything else is the same, which is how the tests play.

`GamePlugins` is what such a program has besides `EnginePlugins`: the people, the sound, the menus, and the files here that let them work together.

| File | Does |
| --- | --- |
| `src/session.rs` | Begins, saves, loads and leaves a game, as the player wants it in the menus and with his keys. A new character gets its number here, and nowhere else. `session/card.rs` says what a save tells about the game, `session/shelf.rs` makes the saves into what the menus show, and `session/keys.rs` has the keys and the settings. |
| `src/session/making.rs` | Makes the game that the player waits for on a thread, because its plugins are read for seconds, and works out a save that is loaded in the pause there too. The loading screen turns meanwhile. |
| `src/share.rs` | Says how much of a frame goes to what comes in, which is cells, things, files and their bytes on the card: an eighth in play and more behind a loading screen, so that a new place comes in over many frames and makes none of them late. |
| `src/arrive.rs` | Opens the loading screen when a game begins or is loaded, at a door and after a fast journey, and says how much of the place is read and in the picture. What begins a game waits until the player sees the screen. |
| `src/arrive/journey.rs` | `Journey` makes a place far away ready before the player is sent there, while he sees the loading screen. Whoever sends him asks it first. |
| `src/rest.rs` | Lets the world rest while whoever plays alone is in a menu, by the command of the simulation for it. A conversation rests the world by itself. |
| `src/pointer.rs` | Holds the pointer of the mouse in the window while somebody plays, and lets it go in a menu and when they go to another window. |
| `src/talk.rs` | Shows a conversation, and hands on what the player says. |
| `src/one_thread.rs` | One thread goes through the steps of a frame, because nearly all of them take a few microseconds and waking another thread takes longer. A step with much to do shares its own work among the threads. |
| `src/beside.rs` | What there is to say on the display while somebody plays: how he is, where he looks, what is in front of him, and the notes. `nvengine-ui-bevy` draws it, out of the menu file of the game or in our own look |
| `src/wrist.rs` | What there is to say in the wrist computer, for as long as it is open: what the player carries, his numbers and where he is on the map. Drops a thing for him, and hangs up the light of the device |
| `src/names.rs` | What things and people are called: what whoever starts the game says, and for the rest what the plugins say |

A save waits up to 30 frames for its picture, which `Shots` of `nvengine-render-wgpu` makes, and goes on without it when nothing is drawn. The time of a save is shown by the clock of the player, for which the crate `jiff` reads the time zone of the system.

What is in front of the player is found by his look and a rough size for everything of one kind, up to three metres away. A wall does not stop the look yet. The size, the distance, the six seconds of a note and the key are choices of this engine.

`LetFallPlugin` is for programs that show something and for no game: with the key K the person or creature in the middle of the picture falls down limp, up to 40 metres away, with a push away from the player. The two walks of `examples/` have it. It gives the player at this machine the permission `physics.write`, which `GamePlugins` does not.

### The order of a frame

A frame has the stages of [nvengine-loop](../nvengine-loop). In the last one, `Present`, whoever has to do with the game has a fixed turn:

1. The menus hear the player, the engine's own menus follow, then the game begins, ends or is loaded (`session.rs`), then the conversation follows (`talk.rs`), and then it is settled which menu is open. That is the order of `MenuSystems`.
2. The world rests or goes on (`rest.rs`), the pointer is held or let go (`pointer.rs`), and what stands beside the world is worked out (`beside.rs`).
3. The scene (`SceneSystems` of [nvengine-render](../nvengine-render)) and the sounds are made of that.

Two steps that share the game or the menus always need an order. Without one the state of a new game was another one after its first 31 ticks when the threads took the steps in another order, and with several players each machine has to have the same game. A test in `tests/walk.rs` looks through all steps of a frame and names two that have none.

## The run log

`run_log::start` starts the log of a run with `nvdiag-log`, or joins the run of the launcher that started the engine. It is here because one crate has to do it for the program; every other crate of the engine writes with the `tracing` macros. The folders of the launch plan have a name in the log, such as `$GAME` and `$MODS`, and other paths are hidden.

When the processor sees only a small part of the graphics card, a game that is drawn writes one line about it with the setting that lifts that (`src/frames/seen.rs`). It makes frames slow, and nobody else can see it in a report.

## The example

`cargo run -p nvengine-app --example first_walk` opens a window with a made-up village in which somebody can play: [how to use it](../../../docs/features/engine-first-walk.md). `examples/first_walk/hands.rs` plays with a keyboard and a mouse that nobody holds, for the tests and for the pictures.

The features `controller` and `sound` link the libraries for a controller and for the sound device. They are off, so that a machine which only builds and checks the engine need not have them.

`nvengine` is a placeholder prefix; the engine has no name yet.
