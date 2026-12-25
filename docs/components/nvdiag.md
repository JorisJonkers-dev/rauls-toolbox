# nvdiag

Diagnostics for every product ([ADR 0046](../adr/0046-one-component-for-diagnostics.md)): benchmark reports, stability reports, the support bundle and the run log. It may depend on `nvbase`; the engine may depend on `nvdiag-contract`, and its programs may link `nvdiag-log`. How the run log works is in [docs/design/logging.md](../design/logging.md), and how to read one in [docs/features/run-logs.md](../features/run-logs.md).

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvdiag-contract`](../../crates/nvdiag-contract/) | contract | Versioned documents: benchmark report, stability report, support bundle manifest and the lines of the run log, with JSON schemas. |
| [`nvdiag-log`](../../crates/nvdiag-log/) | service | The run log (ADR-0012), moved from `nvmod-runlog`: the `tracing` subscriber and the thread that writes `logs/<run_id>.ndjson`, redaction, a level per module, the last debug records after an error or a crash, segments and removal of old runs; and the reader. Used by the programs `raul` and `raul-legacy`, by `raul-runner` and `raul-drivers`, and by `nvdiag-api`. |
| [`nvdiag-testkit`](../../crates/nvdiag-testkit/) | testkit | Test support of the family; it generates the `covers` and `ids` of `catalogue/nvdiag/`. |
| [`nvdiag-core`](../../crates/nvdiag-core/) | domain | Verdict rules: a benchmark against a budget, a stability report as pass or fail, a bundle manifest for unsafe entries; and the query language of the run log. |
| [`nvdiag-api`](../../crates/nvdiag-api/) | service | The job that shows, filters and counts the run logs. `raul logs` is its command. |

## Tests

```
cargo nextest run --locked -p nvdiag-api -p nvdiag-contract -p nvdiag-core -p nvdiag-log -p nvdiag-testkit
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
