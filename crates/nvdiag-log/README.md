# nvdiag-log

The local run log of nvmod (ADR-0012): the tracing subscriber that writes logs/<run_id>.ndjson, structural and pattern redaction, rotation, and the reader. The layout of a line is `nvdiag_contract::log`, described in [docs/design/logging.md](../../docs/design/logging.md). Nothing leaves the machine.

Role: service. The run log is a tracing subscriber that writes a file, so most files are edge files. It is the log adapter of the diagnostics component (ADR 0046), but it keeps the role `service` and not `adapter` because `nvmod-runner` (a service) depends on it. The state folder and the environment variables it reads (`NVMOD_STATE_DIR`, `NVMOD_RUN_ID` and the others) are unchanged.

Edge files: `src/layer.rs`, `src/reader.rs`, `src/redact.rs`, `src/session.rs`, `src/state.rs`, `src/time.rs`.

## To tighten

- What standard error shows is not redacted yet.
- The header names `nvmod` as the program, whoever starts the session.
- The redaction rules (`secret.rs`, `redact.rs`) are pure and would be separated from the writes into `nvdiag-core`; the role becomes `adapter` when no domain or service crate depends on this crate.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-runlog.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
