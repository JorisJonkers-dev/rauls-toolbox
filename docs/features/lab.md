# Development lab

Summary: commands (`cargo xtask lab`) and tools for contributors that make synthetic plugins and check an engine, keeping results outside the repository.

The lab is for contributors. It keeps a store outside the repository, takes ids and not paths, and returns numbers and
verdicts. It never returns bytes of a game file. Today it can report its state, list stored runs, write a synthetic plugin
with made-up content, and ask an engine program to describe itself.

## State

Partly built. The four requests below are jobs of `raul` in a build with the feature `lab`: commands for a person, and
the tool set `lab` of [`raul mcp`](raul-mcp.md) for an assistant. The feature is off by default and in every release, so
the `raul` of a player has no word of the lab. The plan in section 14 of [docs/PLAN.md](../PLAN.md) adds jobs, locks, a
supervisor, test runs, logs, benchmarks, frames and parity checks. None of those exists yet.

## How to use it

In a checkout, `cargo xtask lab` builds `raul` with the lab in it and starts it:

```sh
cargo xtask lab status
cargo xtask lab fixture generate made-up --master MadeUp.esm --records 3
cargo xtask lab runs list --store ~/scratch/lab-store
cargo xtask lab engine check --engine ~/scratch/some-engine --json
cargo xtask lab --help
```

| Command | Does |
| --- | --- |
| `status` | Prints the lab version, the protocol version, the run count and whether an engine and game data are configured |
| `runs list` | Lists stored runs, oldest first |
| `fixture generate <name>` | Writes a synthetic plugin with made-up content into the store and reads it back. Options: `--master <name>` (a file name without a folder that ends in `.esm` or `.esp`; repeatable; no file is opened), `--master-flag`, `--records <n>` |
| `engine check` | Asks the engine program to describe itself and compares its verbs (`describe`, `check`, `play`, `scene`) with the protocol |

Options come after the command. `--json` prints the result as JSON. The store is `--store`, else `RAUL_LAB_STORE`, else
`$XDG_STATE_HOME/raul-lab`. The engine is `--engine`, else `RAUL_LAB_ENGINE`.

Agent sessions in this repository start the tool server by themselves: `.agents/mcp.toml` has its command, which is
`cargo run --quiet --locked --package raul --features lab -- mcp --tools lab`. The first start in a fresh checkout builds
`raul`, which takes a minute or more, and a session may not wait that long. Run `cargo xtask lab status` once before.
The tools are `lab_status`, `lab_runs_list`, `lab_fixture_generate` and `lab_engine_check`. They take what the commands
take, except the store and the engine: those are paths, so only the command line and the environment name them.

## What happens

- A store folder inside a git repository is refused (exit 2), and so is a fixture that exists already.
- A fixture name is lower-case letters, digits, `-` and `_`. A request that makes a run prints `run: <id>` and the
  verdict; `fixture generate` and `engine check` each store a run.
- With no engine configured, `engine check` reports `unavailable`, lists all four verbs as missing and exits 0. An engine
  whose verbs are not those of the protocol is `fail` and exit 1.
- Bad arguments, such as a missing fixture name, exit 5.
- A result has a class: anyone, this machine only, or nobody. What the tool server answers goes to a model, so it gives only
  results of the first class. All four requests give such results today.
- Home folder, user name, email addresses and account-like numbers are replaced before a line reaches the stored log.
- What an engine prints does not pass through: only the words that are verbs of the protocol are kept, and the rest is
  counted.

## Limits and known faults

- Only four requests exist. There is no test run, job queue, log reader, benchmark or frame capture yet.
- Results of the lab come from made-up files and the engine's own answers; the lab does not read game files today.
- The lab is not shipped to players.

## Where it lives

- Crates: [`nvdev-lab`](../../crates/nvdev-lab/) (the lab and its jobs), [`raul`](../../crates/raul/) (the feature `lab`),
  [`nvdev-testctl-proto`](../../crates/nvdev-testctl-proto/). Component: [nvdev](../components/nvdev.md).
- Tests: unit tests in the crates, a run of the program with and without the feature in `crates/raul/tests/program.rs`, and
  the canary test `crates/nvdev-lab/tests/canary.rs`, which plants a made-up byte string and checks that it reaches no
  result, answer of a job, error or stored file.
