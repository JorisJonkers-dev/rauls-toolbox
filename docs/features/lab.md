# Development lab

Summary: a small command line (`lab`) and tool server that make synthetic plugins and check an engine, keeping results outside the repository.

The lab is for contributors. It keeps a store outside the repository, takes ids and not paths, and returns numbers and
verdicts. It never returns bytes of a game file. Today it can report its state, list stored runs, write a synthetic plugin
with made-up content, and ask an engine program to describe itself.

## State

Partly built. The four requests below exist on the `lab` command line and on the MCP server `nvdev-mcp` (one tool per
request, no logic of its own). The plan in section 14 of [docs/PLAN.md](../PLAN.md) adds jobs, locks, a supervisor, test
runs, logs, benchmarks, frames and parity checks. None of those exists yet.

## How to use it

```sh
lab --store ~/scratch/lab-store status
lab --store ~/scratch/lab-store fixture generate made-up --master MadeUp.esm --records 3
lab --store ~/scratch/lab-store runs list
lab --store ~/scratch/lab-store --engine ~/scratch/some-engine engine check --json
```

| Request | Does |
| --- | --- |
| `status` | Prints the lab version, the protocol version, the run count and whether an engine and game data are configured |
| `runs list` | Lists stored runs, oldest first |
| `fixture generate <name>` | Writes a synthetic plugin with made-up content into the store and reads it back. Options: `--master <file>` (repeatable, ends in `.esm` or `.esp`), `--master-flag`, `--records <n>` |
| `engine check` | Asks the engine program to describe itself and compares its verbs (`describe`, `check`, `play`, `scene`) with the protocol |

`--json` prints the result as JSON. The store is `--store`, else `RAUL_LAB_STORE`, else `$XDG_STATE_HOME/raul-lab`. The
engine is `--engine`, else `RAUL_LAB_ENGINE`.

## What happens

- A store folder inside a git repository is refused (exit 1).
- A fixture name is lower-case letters, digits, `-` and `_`. A request that makes a run prints `run: <id>` and the
  verdict; `fixture generate` and `engine check` each store a run.
- With no engine configured, `engine check` reports `unavailable`, lists all four verbs as missing and exits 0.
- Bad arguments exit 2 (checked with a missing fixture name).
- Home folder, user name, email addresses and account-like numbers are replaced before a line reaches the stored log.
- What an engine prints does not pass through: only the words that are verbs of the protocol are kept, and the rest is
  counted.

## Limits and known faults

- Only four requests exist. There is no test run, job queue, log reader, benchmark or frame capture yet.
- Results of the lab come from made-up files and the engine's own answers; the lab does not read game files today.
- The lab is not shipped to players.

## Where it lives

- Crates: [`nvdev-lab`](../../crates/nvdev-lab/), [`nvdev-lab-cli`](../../crates/nvdev-lab-cli/),
  [`nvdev-mcp`](../../crates/nvdev-mcp/), [`nvdev-testctl-proto`](../../crates/nvdev-testctl-proto/). Component:
  [nvdev](../components/nvdev.md).
- Tests: unit tests in the crates, and the canary test `crates/nvdev-lab/tests/canary.rs`, which plants a made-up byte
  string and checks that it reaches no result, error or stored file.
