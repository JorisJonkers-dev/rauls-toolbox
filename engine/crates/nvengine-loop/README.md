# nvengine-loop

The engine steps the simulation. This crate starts it from the plugins of a launch plan, says in which stages a frame runs, owns the game that runs, and hands what its ticks gave to the rest of the engine.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md).

| Item | Is |
| --- | --- |
| `LoopPlugins` | The one plugin group of this crate. It adds Bevy's `TimePlugin` too, so no other crate does. |
| `Stage` | The four stages of a frame, `Input`, `Step`, `Mirror` and `Present`, as system sets in `Update`. A system says in which one it is and nothing about the systems of other crates. |
| `PluginFiles`, `PluginProblem` | The plugins of a launch plan. `find` looks for their files, and `start` reads them and gives a simulation with everything that is wrong with a plugin. `nvengine check` uses it, and so will `play`. |
| `PluginFiles::said`, `Records`, `Described` | What the plugins say for the player about things, people and places: names, values, weights, pictures and texts, what no list shows, and what the map of a land shows (`WorldMap`). The simulation has none of it, because nothing in it depends on one. It is read once, with the first game that starts |
| `PluginFiles::for_a_session` | What is played, for a session: the game and its plugins with the digest of each file. It reads every plugin whole, so it is called when a session begins, on another thread, and never for a player alone. 1 GB takes 0.6 seconds on a Ryzen 7 5800X3D, 5 seconds without SHA-256 in the processor, and longer from a slow disk. |
| `RunningGame` | Resource: the simulation in the hands of the engine. Put it in to start a game, take it out to end one, and let `ends` drop it on another thread. It sends commands, saves and loads. What a load did not find as it was left is in its `LoadReport` and in the run log. `loader` works out the state of a save on another thread, and `take_up` goes on from it. `load_without` goes on without damaged sections. `played` says which game it is, and `plugin_of` which plugin first had a form. |
| `TICKS_PER_SECOND`, `MOST_TICKS_PER_FRAME` | The two settings of the clock |
| `Saves`, `SaveReader`, `SaveFolder` | `Saves` is the resource that writes the game to the disk, lists what is there and loads it. `Saves::reader` loads one on another thread, for a game that is not in the app yet, and for the one that runs with its `RunningGame::loader`. `SaveFolder` is the seam `SaveStore` of `nvsim-save` over `nvbase-files` |
| `drop_beside` | Drops something on a thread of its own, such as a list of everything that is placed |
| `follow`, `Deltas` | `follow` asks for one kind of row, and from then on the resource `Deltas` of that kind has what this frame changed |
| `Frame` | Resource: how many ticks the frame made, how far it is between two ticks, the events, and the answers to commands |

## From a launch plan to a simulation

- `nvdata-vfs` says which copy of a plugin wins. Only loose files count: no archive is opened for a plugin.
- The models are looked for in the folders and in the archives of the plan, and handed to the simulation, so that things hold a body with their own shapes. They are read before anybody comes near them (see [Ahead of the ticks](#ahead-of-the-ticks)). An archive that cannot be read is left out with a line in the log, and a model that cannot be read with one in `Simulation::models`. The picks of asset groups in a plan do not count yet.
- A plugin that no folder has is an error, because the plan does not fit the disk any more. Everything that is wrong inside a plugin is a `PluginProblem`, and the simulation starts without what it names.
- The launch plan says which game is played. `PluginFiles::played` gives the row of the table in `nvplay-contract` for it, with everything that depends on the game.
- A new game begins on the first day of that row. `Simulation::start_on` gets it, because `nvsim` does not know the table.
- The layouts of the records are those of the game that runs. For Tale of Two Wastelands that is New Vegas for every plugin, also for those of Fallout 3, because they were converted for New Vegas `[documented]`. That no record of them keeps a layout of Fallout 3 is a `[hypothesis]` with the observation request [ttw-converted-records](../../../specs/observations/ttw-converted-records.md).
- The number of plugins has no limit of this crate ([ADR 0049](../../../docs/adr/0049-no-fixed-limit-on-plugins-and-mods.md)). One file is open at a time.

## A frame

`Step` hands the wall time of the frame to the loop of the simulation, which makes the ticks that are due: none in a fast frame, several in a slow one, and never more than its clock allows. `Deltas` then has one delivery for every tick, the oldest first. It has a full one before them in the first frame of a game and after a load, also in a frame without a tick. When the game is gone, that one is full and empty, so whoever shows rows drops them all.

A large game has a million references, and the picture would stand still for two seconds if their rows came in one frame. So `Deltas::start` has at most 2,000 rows of a kind, because that frame also drops the game before, and `Deltas::more` has at most 20,000 of the others in each frame after it, while the game goes on. No tick says anything of a form whose row has not come. `Deltas::all` goes through everything of a frame, and `Deltas::left` says how many rows are still to come. A test and a picture say how long a frame is, and get all rows at once.

`Frame::fraction` is the time since the last tick in parts of a tick. What is drawn stands that far between the last two ticks, so a picture is one tick behind the simulation.

## Ahead of the ticks

A tick needs the models of the things around every player, what is solid there, and when somebody dies his skeleton. Whatever is missing it makes itself, which can take many times as long as the rest of the tick. So a thread with the name `ahead` makes it before (`src/ahead.rs`): one piece after another and the nearest first, as `NeededSoon` of [`nvsim-game`](../../../crates/nvsim-game/README.md) says. `RunningGame` asks for the next piece after the ticks of a frame.

- **No tick waits for the thread, and none comes out differently without it.** `RunningGame::made_in_ticks` counts what the ticks had to make themselves.
- Whoever sends the player to a place far away says so with `RunningGame::expect` before. The thread then makes that place first, 16 cells in each piece, and `is_ready` says when a tick can bring somebody there without making anything itself. `Journey` of [nvengine-app](../nvengine-app) waits for it behind the loading screen.
- The first ticks after a start or a load come before the thread could make anything. The loading screen is there for as long.

## The clock

The clock has two settings, declared in `src/settings.rs`. Their defaults are those of a new clock of `nvsim-core`.

- `loop.ticks-per-second` belongs to the game. A new value goes into every save from then on and counts from the load of such a save, because a rate never changes in the middle of a game. A save from before the change keeps its own. A game that is started or loaded brings its rate with it, and what was chosen before is gone.
- `loop.most-ticks-per-frame` belongs to the player and counts in the next frame. No tick depends on it.

## Commands

`RunningGame::send` gives a command the next number of its source and the next tick. The number is one above the highest that the simulation took, so it goes on behind the numbers of a save that was loaded. When there is no higher number, the command is not sent. `RunningGame::send_for` names a later tick; the input uses it with `RunningGame::ticks_due`, so that each tick of a slow frame gets its own commands. In a session the host numbers the commands; that is not built yet.

A command that is refused has a line in the run log with its sender, its number and the reason. After 100 of them the log only says how many there are, once for every 100 more. The reason holds ids and no text of a record.

## Saves

`Saves::save` copies the state at the end of the last tick and returns, so it costs the frame the copy and no more. A thread turns the copy into a file while the game goes on. When it is through, `Saves::last` says how it ended, and so does the run log.

- **A save of another game is refused**, and the error names both. The head of a save has its plugins, and the main files among them say what was played: New Vegas, Fallout 3, or both in one, which is a game of its own. So this holds for the saves of older programs too. A save of a made-up world, which has no main file, is refused by nothing.
- **A whole save has the name at every moment.** The bytes go to a new file, which is flushed to the disk and then takes the name of the old one. So a save that fails leaves the one before it. There is one exception: when only the last flush, that of the name, fails, the new save is there already. It still counts as failed, because a power cut could bring the old one back. What a crash leaves of a new file is replaced by the next save of that name.
- **One save is written at a time.** A second one is refused with `NotSaved::Busy`, and the game decides whether it tries again. `Saves::save_next` takes the next name of a character, with its turns.
- **A picture can come later.** Who asks for a save says whether one follows, and the frame that has it gives it with `Saves::give_picture`. It is made into a file in the thread of the save. The save is whole before that, and it goes on without the picture when none comes.
- **`Saves::list` is what the last look found**, and it never waits. A look runs in the thread too: at the start with `Saves::look`, and after everything that changes a save. A name that no list has yet can still be loaded.
- **The list costs one read for each save**, however large it is.
- **`Saves::load` waits for the save that is being written**, because it can be the one that is asked for. So does whoever drops `Saves`, which the end of the program does.
- When the game saves by itself, and how many of those saves it keeps, is for who asks for the save.

Tests set Bevy's `TimeUpdateStrategy`, so no test depends on the clock of the machine.
