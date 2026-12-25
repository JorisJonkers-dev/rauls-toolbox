# nvengine-loop

The engine steps the simulation. This crate says in which stages a frame runs, owns the game that runs, and hands what its ticks gave to the rest of the engine.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md).

| Item | Is |
| --- | --- |
| `LoopPlugins` | The one plugin group of this crate. It adds Bevy's `TimePlugin` too, so no other crate does. |
| `Stage` | The four stages of a frame, `Input`, `Step`, `Mirror` and `Present`, as system sets in `Update`. A system says in which one it is and nothing about the systems of other crates. |
| `RunningGame` | Resource: the simulation in the hands of the engine. Put it in to start a game, take it out to end one. It sends commands, saves and loads. |
| `follow`, `Deltas` | `follow` asks for one kind of row, and from then on the resource `Deltas` of that kind has what this frame changed |
| `Frame` | Resource: how many ticks the frame made, how far it is between two ticks, the events, and the answers to commands |

## A frame

`Step` hands the wall time of the frame to the loop of the simulation, which makes the ticks that are due: none in a fast frame, several in a slow one, and never more than its clock allows. `Deltas` then has one delivery for every tick, the oldest first. It has a full one before them in the first frame of a game and after a load, also in a frame without a tick. When the game is gone, that one is full and empty, so whoever shows rows drops them all.

`Frame::fraction` is the time since the last tick in parts of a tick. What is drawn stands that far between the last two ticks, so a picture is one tick behind the simulation.

## Commands

`RunningGame::send` gives a command the next number of its source and the next tick. The number is one above the highest that the simulation took, so it goes on behind the numbers of a save that was loaded. When there is no higher number, the command is not sent. In a session the host numbers the commands; that is not built yet.

A command that is refused has a line in the run log with its sender, its number and the reason. After 100 of them the log only says how many there are, once for every 100 more. The reason holds ids and no text of a record.

Tests set Bevy's `TimeUpdateStrategy`, so no test depends on the clock of the machine.
