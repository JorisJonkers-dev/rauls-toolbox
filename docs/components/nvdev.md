# nvdev

Development tooling: the lab, the test-control wire types and the cross-family tests. Nothing here is shipped to players or published. No released program links a crate here: `raul` links `nvdev-lab` only in a build with the feature `lab`, which no release has.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvdev-systest`](../../crates/nvdev-systest/) | support | Test level T2 for the root workspace: tests that need more than one crate family at once (data, simulation, play). |
| [`nvdev-synth`](../../crates/nvdev-synth/) | testkit | Synthetic test worlds made by code: fake game installs, plugins, archives, installer packages, mod archives, plugin sets. See [Synthetic worlds](../testing.md#synthetic-worlds). |
| [`nvdev-materials`](../../crates/nvdev-materials/) | testkit | Worn materials made by code for the demo world: colours, bumps and shine of walls, roads, metal and cloth, as picture files. |
| [`nvdev-lab`](../../crates/nvdev-lab/) | support | The development lab as a library, and its requests as jobs of Raul's registry. |
| [`nvdev-testctl-proto`](../../crates/nvdev-testctl-proto/) | contract | Wire types of the engine test-control channel: the lab sends a command, the engine answers. |

The lab keeps its store outside the repository and returns numbers and verdicts. It never returns bytes of a game file, and frames reach a local development session only. Its requests are jobs in a build of `raul` with the feature `lab`: commands (`cargo xtask lab`) and tools (`raul mcp --tools lab`), see [the lab](../features/lab.md). `nvdev-systest` is test level T2 for the root workspace: tests that cross crate families.

Still to come, each with its first caller: `nvdev-parity` (comparators, scenario schema) and `nvdev-harness` (the capture plugin for the original game, with its own target). The lab grows by the phases L0 to L6 in section 14 of [docs/PLAN.md](../PLAN.md).

## Tests

```
cargo nextest run --locked -p nvdev-systest -p nvdev-synth -p nvdev-materials -p nvdev-lab -p nvdev-testctl-proto
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
