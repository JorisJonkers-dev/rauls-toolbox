# nvmod-runner

The one subprocess runner of nvmod: argument vector, timeout, output cap and a scrubbed environment (ADR-0005).

Role: service. The one place that starts a program (ADR-0005): argument vector, timeout, output cap, scrubbed environment. `program.rs` and `runner.rs` do input and output. It is a service, not an adapter, because `nvmod-plan` and `nvmod-tools` (services) depend on it. The test `tests/no_command_elsewhere.rs` walks every crate folder of the component and lists the files that may still start a process.

Edge files: `src/program.rs`, `src/runner.rs`.

## To tighten

- It leaves for `nvbase-process` and merges with `raul-runner`; the callers would reach it through a seam instead of linking it. Its only need from `nvmod-instance` (the stop flag) is now `nvbase_jobs::cancel`, but it stays here for two reasons: `runner.rs` reads the run id of the run log (`nvdiag_log::run_id`) and caps the standard error with `nvdiag_log::capped_stderr`, and `nvbase-process` may not depend on `nvdiag-log`; and its unit tests use `nvmod-testkit` (`covers`, `write_script`), which a base crate may not use even as a dev-dependency. Moving it needs a run-context seam and a testkit that base crates may use.
- The SHA-256 of a tool is `nvbase_digest::Sha256`, shared with the other `nvmod` crates and `nvplay-contract`; `lodwright-contract` keeps its own `sha2` wrapper, with a `sha256:` prefix and a length, outside this change.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-runner.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
