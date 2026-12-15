# raul-runner

The one subprocess runner of the Toolbox (ADR-0007 of the old repository): an argument vector, never a shell line; a timeout; an output size cap; a scrubbed environment; and the program's SHA-256 re-verified before each run when the caller pins one. `Runner::run_streaming` is its streaming mode for long jobs: a process group, each output line as it is printed, and a stop that asks first and forces after a grace period.

Role: service; the files that start processes are its edge. It overlaps `nvmod-runner` (its origin) and `nvbase-process`; the three are not merged yet. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-runner.toml`). See [docs/components/raul.md](../../docs/components/raul.md).
