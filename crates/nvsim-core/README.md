# nvsim-core

What every simulation crate shares. It knows no rule of the game: the types of commands and events are parameters, and each domain crate owns its own.

Role: `domain`. No file, no clock, no process. The design is in [docs/design/engine-extension.md](../../docs/design/engine-extension.md).

| Module | Holds |
| --- | --- |
| `ids` | `ModId`, `PeerId`, `StoreId`, `SystemId` and `Tick` |
| `store` | `Store`: the values of one domain by form. It notes in which tick each value changed and who changed it, and `changed_since` names what a reader has to learn. Writing goes through a `StoreMut`, which carries the tick and the `Origin` |
| `stores` | `Stores`: every store of a world under its name. A `StoreKey` gives the store with the type of its values |
| `schedule` | `SimSystem`: a part of the simulation that runs once per tick and keeps nothing itself. `Access` says which stores it reads and writes, what it runs after, and whether it may run scripts. `Schedule` puts the systems in one order |
| `change` | `Change`: the stores and the event log in the hands of one writer for one tick. Every change and every event made through it carries the same `Origin`, so a command, a system and a script write through the same functions of a domain |
| `hash` | `StateHash`: one SHA-256 of the state. A type says with `HashState` what of it is state |
| `command` | `CommandEnvelope` with its `CommandSource`; `Inbox`, which takes every command once and gives one `CommandBatch` per tick in one fixed order; `Gate`, which every command passes; and an `Answer` for each |
| `event` | `EventLog`: one list for all domains with a number that never repeats. Every reader keeps its own position. `Origin` says who caused an event, and `began_with` follows the causes back to the first |
| `clock` | `TickClock`: turns wall time into a whole number of ticks and a fraction for drawing between two |

The same commands in the same tick give the same batch on every machine, whatever order they arrived in. That is what co-op and replay build on.

## The order of systems

The order follows from what the systems state and from their names, never from the order in which they were added:

1. A system runs after those it names with `Access::after`.
2. A system that reads a store runs after the systems that write to it, unless an order between the two is stated.
3. Two systems that write to one store need an order between them, stated or by way of other systems. Without one the schedule is refused, and so is a circle. A system that runs scripts counts as a writer of every store.
4. Where that leaves a choice, the name decides.

A system gets only the stores it stated; touching another one is a fault that stops the program at once, in every build. `Schedule::stages` cuts the order into groups whose systems do not touch what another of the group writes. A system that runs scripts is a group of its own. Today the groups run one after another.

## State and its hash

State lives in stores and nowhere else. A store visits its forms in the order of their ids, so its digest does not depend on the order in which values were put in, nor on when they changed. The digest of all state is made from the name and the digest of every store, in the order of the names.

- Numbers are hashed as little-endian bytes, and a list or a text has its length first.
- A value that may differ in its last bit between two machines is given with `StateHash::rounded`, and its step stands next to the field. `Precision::Rounded` then counts it in whole steps; `Precision::Exact` counts every bit. Co-op compares the first, a replay the second.
- The rounding uses division, a cast and a comparison only. Every value that is not a number counts as the same one.
- A type never walks a hash map in `HashState`, because the order of a hash map differs between machines.

## Numbers

`cargo bench -p nvsim-core --bench store`, on a desktop with an 8-core x86-64 processor. One store holds 100,000 forms; a value is a form id, three rounded floats, a number and a flag. A tick at 60 per second is 16,667 µs.

| What | Middle | Best |
| --- | --- | --- |
| Change 1,000 of the 100,000 forms in one tick | 104 µs | 96 µs |
| Ask what changed since the last tick | 83 µs | 80 µs |
| Forget the ticks that are too old | under 1 µs | under 1 µs |
| Hash all 100,000 forms, exact | 2,873 µs | 2,814 µs |
| Hash all 100,000 forms, rounded | 4,094 µs | 4,027 µs |

Changing and asking cost about 1 per cent of a tick together. Hashing a store of this size takes a sixth of a tick, and a quarter with rounding, so it is not something to do in every tick: co-op hashes every few ticks, and a shard per cell keeps each hash small. While other builds ran on the same machine, every number was up to twice as high.
