# nvsim

Game simulation, one crate per game system, written from `specs/`. Never Bevy, never a GPU.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvsim-core`](../../crates/nvsim-core/) | domain | What every simulation crate shares, without a rule of the game: commands in one order, the event log, the tick clock, and the stores that hold all state with one hash of it. |
| [`nvsim-save`](../../crates/nvsim-save/) | domain | The save file of the engine as bytes: its header, the sections that the crates of the simulation hand it, and keys that outlast a load order. It knows no part by name. |
| [`nvsim-world`](../../crates/nvsim-world/) | domain | What a plugin places in the world: each reference from its record to its position in play, its row, its command, its event and its save section. The pattern for every later domain. |
| [`nvsim-time`](../../crates/nvsim-time/) | domain | The clock of the game: the date, the speed, the globals that show them, and which cells are reset. |
| [`nvsim-weather`](../../crates/nvsim-weather/) | domain | The weather of the game: which weather is on where each player is, how one goes over into the next, the wind, and day, night and the moon as the climate has them. |
| [`nvsim-items`](../../crates/nvsim-items/) | domain | What containers and people hold: stacks of things, how they go from one to another and into the world, and what a container starts with. |
| [`nvsim-game`](../../crates/nvsim-game/) | domain | The domains joined into one simulation: it starts from the plugins, saves, and goes on from a save. |
| [`nvsim-coop`](../../crates/nvsim-coop/) | domain | A session of a host and its peers: every machine runs the simulation, the host orders the commands, and a machine that differs is repaired. |
| [`nvsim-net`](../../crates/nvsim-net/) | domain | The seam between a session and a link: channels, a loopback, and the messages with their version and their limits. |
| [`nvsim-moddata`](../../crates/nvsim-moddata/) | domain | What code mods keep in the simulation: declared values for each mod, with limits and a part of the save for each mod. |
| [`nvsim-almanac`](../../crates/nvsim-almanac/) | domain | Where the sun, the moon, the planets and the stars are for a date, a time and a place on Earth. The simulation does not use it: the engine draws its sky from it. |
| [`nvsim-menu`](../../crates/nvsim-menu/) | domain | The tiles of a menu from its file: traits that follow each other, rows from templates, the pointer, and the paths by which scripts name a tile. The simulation does not use it: a tree is what one player sees. |
| [`nvsim-scenery`](../../crates/nvsim-scenery/) | domain | The records of what only looks: nothing in the game asks for them. Whose far land a worldspace shows, and the marks of placed things for it. |
| [`nvsim-testkit`](../../crates/nvsim-testkit/) | testkit | What the tests share: generated plugins, and whole games with their commands from a seed. |
| [`nvsim-script`](../../crates/nvsim-script/) | domain | The scripts: the interpreter, the system that runs them in every tick, what their variables and the globals hold, and the table that binds script functions to their bodies and to the capabilities that those are given. |

## Capability traits

A crate here meets the outside only through small traits, one for each purpose. Each has a null fake, a recording fake for tests and one bridge to the real thing. Those that script functions use are in `nvsim-script` ([docs/extension-points.md](../extension-points.md#2-capability-traits-of-the-simulation)).

## Tests

```
cargo nextest run --locked -p nvsim-almanac -p nvsim-coop -p nvsim-core -p nvsim-game -p nvsim-items -p nvsim-menu -p nvsim-moddata -p nvsim-net -p nvsim-save -p nvsim-scenery -p nvsim-script -p nvsim-testkit -p nvsim-time -p nvsim-weather -p nvsim-world
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
