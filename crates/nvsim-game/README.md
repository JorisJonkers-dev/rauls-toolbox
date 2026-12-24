# nvsim-game

The domains of the simulation joined into one, and how it starts from the plugins of a game. Everything that runs the simulation starts it here: the engine, a server without a window, and the lab.

Role: `domain`. No file, no clock, no process. The crate holds registrations and no rule of the game. The design is in [engine-extension.md](../../docs/design/engine-extension.md).

| Item | Is |
| --- | --- |
| `Command`, `Event` | One enum of the commands of every domain, and one of the events. The build joins them from the files in `src/domains/` |
| `Setup` | What a simulation starts from: the load order, the records of its plugins and their layouts, and the order of the code mods |
| `Simulation` | The simulation of a game. `start` gives it with the list of the records that gave no form. `sim` and `sim_mut` give the `SimLoop`, which takes commands, makes ticks and shows the world |

## A new domain

One file in `src/domains/`, like `world.rs`. It exports the `Command` and the `Event` of the crate of the domain, and its function `register` hands over the kinds of form and the stores. The build finds the file, and nobody edits a list. `cargo fmt` does not find it: format it with `rustfmt --edition 2024 <file>`.

Two domains that do not fit together, such as two stores with one name, are a `StartError`, before the first tick.
