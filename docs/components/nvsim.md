# nvsim

Game simulation, one crate per game system, written from `specs/`. Never Bevy, never a GPU.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvsim-core`](../../crates/nvsim-core/) | domain | What every simulation crate shares, without a rule of the game: commands in one order, the event log, the tick clock, and the stores that hold all state with one hash of it. |
| [`nvsim-script`](../../crates/nvsim-script/) | domain | The table that binds script function rows to their bodies, and the host those bodies run against. |

## The host-trait pattern

Every crate here meets the outside through a host trait of its own ([docs/extension-points.md](../extension-points.md)).

## Tests

```
cargo nextest run --locked -p nvsim-core -p nvsim-script
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
