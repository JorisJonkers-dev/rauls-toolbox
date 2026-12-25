# nvengine-loop

The engine steps the simulation. This crate starts it from the plugins of a launch plan, says in which stages a frame runs, owns the game that runs, and hands what its ticks gave to the rest of the engine.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md).

| Item | Is |
| --- | --- |
| `LoopPlugins` | The one plugin group of this crate. It adds Bevy's `TimePlugin` too, so no other crate does. |
| `Stage` | The four stages of a frame, `Input`, `Step`, `Mirror` and `Present`, as system sets in `Update`. A system says in which one it is and nothing about the systems of other crates. |
| `PluginFiles`, `PluginProblem` | The plugins of a launch plan. `find` looks for their files, and `start` reads them and gives a simulation with everything that is wrong with a plugin. `nvengine check` uses it, and so will `play`. |
| `RunningGame` | Resource: the simulation in the hands of the engine. Put it in to start a game, take it out to end one. It sends commands, saves and loads. What a load did not find as it was left is in its `LoadReport` and in the run log. `load_without` goes on without damaged sections. |
| `follow`, `Deltas` | `follow` asks for one kind of row, and from then on the resource `Deltas` of that kind has what this frame changed |
| `Frame` | Resource: how many ticks the frame made, how far it is between two ticks, the events, and the answers to commands |

## From a launch plan to a simulation

- `nvdata-vfs` says which copy of a plugin wins. Only loose files count: no archive is opened for a plugin.
- A plugin that no folder has is an error, because the plan does not fit the disk any more. Everything that is wrong inside a plugin is a `PluginProblem`, and the simulation starts without what it names.
- The layouts of the records are those of Fallout: New Vegas. The launch plan names no game.
- The number of plugins has no limit of this crate ([ADR 0049](../../../docs/adr/0049-no-fixed-limit-on-plugins-and-mods.md)). One file is open at a time.

## A frame

`Step` hands the wall time of the frame to the loop of the simulation, which makes the ticks that are due: none in a fast frame, several in a slow one, and never more than its clock allows. `Deltas` then has one delivery for every tick, the oldest first. It has a full one before them in the first frame of a game and after a load, also in a frame without a tick. When the game is gone, that one is full and empty, so whoever shows rows drops them all.

`Frame::fraction` is the time since the last tick in parts of a tick. What is drawn stands that far between the last two ticks, so a picture is one tick behind the simulation.

## Commands

`RunningGame::send` gives a command the next number of its source and the next tick. The number is one above the highest that the simulation took, so it goes on behind the numbers of a save that was loaded. When there is no higher number, the command is not sent. In a session the host numbers the commands; that is not built yet.

A command that is refused has a line in the run log with its sender, its number and the reason. After 100 of them the log only says how many there are, once for every 100 more. The reason holds ids and no text of a record.

Tests set Bevy's `TimeUpdateStrategy`, so no test depends on the clock of the machine.
