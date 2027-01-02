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

## Observation runs

Five observation requests wait for a run of the original game (issues #31 to #34; the pages under [specs/observations](../../specs/observations/): `script-int-variable-width`, `script-reference-equality`, `plugin-form-id-above-master-count`, `plugin-record-missing-from-master`, `plugin-form-id-zero-several-masters`). The `observe` command of `nvdev-lab` writes what a run needs and reads what the run prints. No capture plugin takes part, and the scripts are text files that xNVSE compiles at run time with `CompileScript` (specs/script/xnvse-scripts-and-variables.md C20 to C23), because no crate of this project encodes a program back to compiled bytes and the opcodes of the extender's functions are not known.

1. Write the runs: `cargo run -p nvdev-lab --bin observe -- write all --out <folder>`. The command writes one folder per start of the game, under the folder of its request, and says how many starts of the game all requests take. Each start folder holds the plugins (made by code with the writer of `nvdata-testkit`), the script texts under `nvse/user_defined_functions/`, `load-order.txt` and a numbered `START-HERE.txt`. One request alone: `observe write <request id> --out <folder>`.
2. Install a start folder as a mod, with a mod manager or by copying it into the Data folder, and activate its plugins in the order of `load-order.txt`. The tool never changes the game's own folder; everything it writes lies in the folder you chose.
3. Start the game and follow `START-HERE.txt`: a world step when the start needs one, then one console line per request. The script prints its lines into a console output file in the game's installation folder (`Con_SCOF`), prints `done <request id> start=<start name>`, which names the start of the game the file belongs to, and ends the game with `Con_QuitGame`. No player action is needed beyond starting the game and typing the console line. Delete the console output file from the game's folder by hand after the run.
4. Read the run: `cargo run -p nvdev-lab --bin observe -- read <request id> <game folder>/<output file>…`, with one file per start of the request, all files in one command. Each file holds one start: exactly one end marker, which names the start, and only the rows of that start; a start that is missing, named twice, or a row in the file of the wrong start is not decided, with the reason. Every line that begins with the prefix of the tool must belong to one row of the start, with all of the row's keys and a value that parses, in front of the end marker; anything else is not decided, with the line in the reason. The command prints the recorded values and the verdict — as expected, refuted by which row, or not decided and why — and exits 0, 1 or 2 for those three; 3 means a usage or input/output error.

A result comes from the script extender, a compatibility layer: oracle class B, provisional until it is cross-checked on the original game alone ([ADR 0040](../adr/0040-oracle-classes-for-original-game-capture.md)). The request pages keep `status: open` and result "Not run yet." until a person has run them. What a run cannot decide and leaves to the person — the base-game references of row 00 in `script-reference-equality`, the indexes X and Y of the other form of `plugin-form-id-zero-several-masters` — is written in the Inputs section of each page.

## Tests

```
cargo nextest run --locked -p nvdev-systest -p nvdev-synth -p nvdev-materials -p nvdev-lab -p nvdev-testctl-proto
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
