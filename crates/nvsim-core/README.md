# nvsim-core

What every simulation crate shares. It knows no rule of the game: the types of commands and events are parameters, and each domain crate owns its own.

Role: `domain`. No file, no clock, no process. The design is in [docs/design/engine-extension.md](../../docs/design/engine-extension.md).

| Module | Holds |
| --- | --- |
| `ids` | `ModId`, `PeerId`, `SystemId` and `Tick` |
| `command` | `CommandEnvelope` with its `CommandSource`; `Inbox`, which takes every command once and gives one `CommandBatch` per tick in one fixed order; `Gate`, which every command passes; and an `Answer` for each |
| `event` | `EventLog`: one list for all domains with a number that never repeats. Every reader keeps its own position. `Origin` says who caused an event, and `began_with` follows the causes back to the first |
| `clock` | `TickClock`: turns wall time into a whole number of ticks and a fraction for drawing between two |

The same commands in the same tick give the same batch on every machine, whatever order they arrived in. That is what co-op and replay build on.
