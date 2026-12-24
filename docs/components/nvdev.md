# nvdev

Development tooling: the lab, its MCP server, the test-control wire types and the cross-family tests. Nothing here is shipped to players or published. No shipped crate depends on a crate here; the one exception is the engine's test-control channel, which links `nvdev-testctl-proto` behind a feature.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvdev-systest`](../../crates/nvdev-systest/) | support | Test level T2 for the root workspace: tests that need more than one crate family at once (data, simulation, play). |
| [`nvdev-synth`](../../crates/nvdev-synth/) | testkit | Synthetic test worlds made by code: fake game installs, plugins, archives, installer packages, mod archives, plugin sets. See [Synthetic worlds](../testing.md#synthetic-worlds). |
| [`nvdev-lab`](../../crates/nvdev-lab/) | support | The development lab as a library. |
| [`nvdev-lab-cli`](../../crates/nvdev-lab-cli/) | support | The `lab` command line of the development lab. |
| [`nvdev-mcp`](../../crates/nvdev-mcp/) | support | The MCP server of the development lab. |
| [`nvdev-testctl-proto`](../../crates/nvdev-testctl-proto/) | contract | Wire types of the engine test-control channel: the lab sends a command, the engine answers. |

The lab keeps its store outside the repository and returns numbers and verdicts. It never returns bytes of a game file, and frames reach a local development session only. `nvdev-lab-cli` builds the `lab` binary (`--json` prints the lab's result structs; CI calls it). `nvdev-mcp` is the MCP server on standard input and output: one tool per lab request, no logic. `nvdev-systest` is test level T2 for the root workspace: tests that cross crate families.

Still to come, each with its first caller: `nvdev-parity` (comparators, scenario schema) and `nvdev-harness` (the capture plugin for the original game, with its own target). The lab grows by the phases L0 to L6 in section 14 of [docs/PLAN.md](../PLAN.md).

## Tests

```
cargo nextest run --locked -p nvdev-systest -p nvdev-synth -p nvdev-lab -p nvdev-lab-cli -p nvdev-mcp -p nvdev-testctl-proto
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
