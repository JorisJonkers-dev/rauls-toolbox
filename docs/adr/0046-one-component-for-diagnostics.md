# 0046: One component for diagnostics

- Status: Accepted
- Date: 2026-12-14
- Plan: sections 8.3 and 14; decision 63

## Context

Logs, crash reports, benchmarks, stability runs and the support bundle each had a name in the
plan and no common home: `nvmod-runlog` for run logs, `nvbase-crash` and `raul-bench` as
reserved names, soak and smoke runs in the development lab, and a line in the acceptance list
that players keep a benchmark and a stability test. The lab is never shipped and Raul may not
link it, so the player's stability test would have been written a second time. Nothing said
where the next kind of diagnostic goes.

## Decision

A component `kernel/nvdiag` holds diagnostics for every product. Family prefix `nvdiag-`.

| Folder | Package | Role | Holds |
| --- | --- | --- | --- |
| `core/` | `nvdiag-core` | domain | The scenario model; verdict rules for hang, memory growth and crash grouping; comparison with a baseline; the redaction rules |
| `contract/` | `nvdiag-contract` | contract | Versioned documents: run request, run result, benchmark sample, stability verdict, crash report, log record |
| `api/` | `nvdiag-api` | service | The jobs `bench`, `stability` and `collect-bundle`, written against the `EngineDriver` seam |
| `adapters/log/` | `nvdiag-log` | adapter | The log writer: one folder layout, retention, redaction at the writer |
| `testkit/` | `nvdiag-testkit` | testkit | A fake engine driver and synthetic runs |

- Raul calls `nvdiag-api` for `raul bench`, `raul stability`, `raul logs` and
  `raul support-bundle`, and for the matching windows.
- The lab calls the same `nvdiag-api` and adds what only developers have: capture of the
  original game, hidden holdouts, the GPU lanes.
- The engine writes `nvdiag-contract` documents on its event stream. It links the contract
  crate only.
- A new kind of diagnostic is one job in `nvdiag-api` and one document in `nvdiag-contract`.
- `nvdiag` may depend on `nvbase`, `nvdata` and `nvplay`. `nvmod`, `raul`, the tools and the
  lab may depend on it; the engine may depend on `nvdiag-contract`.
- The `EngineDriver` seam moves from `nvdev-lab` to `nvdiag-api`. The names `raul-bench` and
  `nvbase-crash` are dropped; their work is done here. `nvmod-runlog` becomes `nvdiag-log`
  when the mod manager's crates are sorted. No `nvbase-log` is added.
- Frames and pictures rendered from game data stay on the player's machine (rule 1). Nothing
  leaves the machine without an action of the player; a support bundle is redacted and shown
  before it is saved.

Since [ADR 0047](0047-flat-crates-folder.md) the folders are `crates/nvdiag-core`,
`crates/nvdiag-contract` and so on; the packages and roles in the table are unchanged.

## Consequences

- One run implementation serves the player and the developer.
- Results have one format that Raul, the lab and the progress pages read.
- One more component, and the lab changes when the seam moves.
- The crates are added one by one, each with its first caller: the contract and the core
  first.

## Alternatives considered

- **Leave the pieces where the plan named them.** Less to do now; the soak logic and the
  redaction rules would exist twice.
- **Put it all in the lab.** The lab is not shipped.
- **Put it in Raul.** The engine and the mod tools would then depend on the app.

## Amendment of 2026-12-24: engine programs write the run log themselves

The decision above says that the engine links the contract crate only. The owner changed that for
the programs of the engine.

- An engine crate that is a program of its own may link `nvdiag-log` and write the run log: today
  `nvengine-app`, and the host for plugin DLLs of [ADR 0050](0050-plugin-dlls-in-a-sandboxed-host.md)
  once it exists.
- Every other engine crate uses the `tracing` macros and may depend on `nvdiag-contract` only, as
  before.
- The engine still writes its other `nvdiag-contract` documents on its event stream.

The reason is the crash. A program that sends its log to another one loses the last lines when it
crashes, and those matter most. Without Raul, nothing would be kept at all. The cost is that more
than one program opens log files; each run has files of its own, and the run id joins them.
