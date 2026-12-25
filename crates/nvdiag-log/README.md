# nvdiag-log

The local run log of nvmod (ADR-0012): the tracing subscriber that writes logs/<run_id>.ndjson, structural and pattern redaction, rotation, and the reader. The layout of a line is `nvdiag_contract::log`, described in [docs/design/logging.md](../../docs/design/logging.md). Nothing leaves the machine.

Role: service. The run log is a tracing subscriber that writes a file, so most files are edge files. It is the log adapter of the diagnostics component (ADR 0046), but it keeps the role `service` and not `adapter` because `raul-runner` and `nvdiag-api` (services) depend on it. The state folder and the environment variables it reads (`NVMOD_STATE_DIR`, `NVMOD_RUN_ID` and the others) are unchanged.

`WriteFilter` gives each module its own level and can be replaced while the program runs. A `debug` record that the filter leaves out waits in memory for 30 seconds, and reaches the file when an error follows. A run of more than two seconds also keeps these records in `<run>.recent`, so that the next start can add them to the log of a run that crashed.

On standard error only clear secrets are masked. Folders and file names stay, because the player needs them to act on a message.

The thread that logs only collects the values and puts them in a queue of at most 4 MiB. A thread of its own redacts, formats and writes. Without room an `info` record is lost at once and a `warn` or `error` after 50 ms; the log says how many. A record that equals one of the last 5 seconds in everything but time, number and tick is counted, and one record with `repeated` stands for them. A run is split into files of 8 MiB, `<run>.ndjson`, `<run>.0001.ndjson` and so on, of which the first and at least the last 16 MiB are kept.

A program that finds a run id in `NVMOD_RUN_ID` joins that run and writes `<run>.<program>-<process>.ndjson`. Only the program that began the run removes old runs, and none that a program still writes. `RunReader` reads the logs of all programs of a run as one.

Edge files: `src/layer.rs`, `src/reader.rs`, `src/recent.rs`, `src/redact.rs`, `src/run_reader.rs`, `src/segments.rs`, `src/session.rs`, `src/state.rs`, `src/time.rs`, `src/writer.rs`.

## To tighten

- The redaction rules (`secret.rs`, `redact.rs`) are pure and would be separated from the writes into `nvdiag-core`; the role becomes `adapter` when no domain or service crate depends on this crate.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-runlog.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
