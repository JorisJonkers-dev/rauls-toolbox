# nvbase

Foundation with no game knowledge: relative paths that cannot leave their root, SHA-256 digests, fixed command lines, the shape of a job, schema version checks and build-script helpers. Tiny and near frozen. Every other component may depend on it; it depends on none.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvbase-digest`](../../crates/nvbase-digest/) | domain | SHA-256 of bytes and readers as one digest type with lower-case hex text. |
| [`nvbase-discover`](../../crates/nvbase-discover/) | support | Build-script helpers that find entries as files, so that nobody keeps a list by hand. |
| [`nvbase-jobs`](../../crates/nvbase-jobs/) | domain | The uniform shape of a long-running job: progress and outcome; `cancel`, the cooperative stop flag; and `budget`, the count that bounded readers share across threads. |
| [`nvbase-paths`](../../crates/nvbase-paths/) | domain | Relative paths that cannot leave their root. |
| [`nvbase-process`](../../crates/nvbase-process/) | service | Fixed command lines for running other programs, and the one check whether a program runs: running, not running or unknown, from `/proc` on Linux and the process list on macOS and Windows, behind a seam (`ProcessSource`) with a fake (`FakeProcesses`). Callers that guard a write never take unknown for not running. |
| [`nvbase-time`](../../crates/nvbase-time/) | service | UTC time as whole seconds with no time zone database: the `Clock` trait with a system clock and a fixed fake, `Monotonic` for elapsed time with a manual fake that tests move themselves, and the civil date arithmetic. |
| [`nvbase-schema`](../../crates/nvbase-schema/) | domain | Schema version checks for contracts. |

## Tests

```
cargo nextest run --locked -p nvbase-digest -p nvbase-discover -p nvbase-jobs -p nvbase-paths -p nvbase-process -p nvbase-schema -p nvbase-time
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
