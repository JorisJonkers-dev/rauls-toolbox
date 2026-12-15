# nvdiag

Diagnostics for every product ([ADR 0046](../adr/0046-one-component-for-diagnostics.md)): benchmark reports, stability reports and the support bundle. It may depend on `nvbase`; the engine may depend on `nvdiag-contract`. The job crate (`nvdiag-api`) joins with its first caller.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvdiag-contract`](../../crates/nvdiag-contract/) | contract | Versioned documents: benchmark report, stability report and support bundle manifest, with JSON schemas. |
| [`nvdiag-log`](../../crates/nvdiag-log/) | service (5 edge files) | The local run log (ADR-0012), moved from `nvmod-runlog`: the tracing subscriber that writes logs/<run_id>.ndjson, structural and pattern redaction, rotation. Used by `nvmod-runner` and `nvmod-cli`. |
| [`nvdiag-testkit`](../../crates/nvdiag-testkit/) | testkit | Test support of the family; it generates the `covers` and `ids` of `catalogue/nvdiag/`. |
| [`nvdiag-core`](../../crates/nvdiag-core/) | domain | Verdict rules: a benchmark against a budget, a stability report as pass or fail, a bundle manifest for unsafe entries. |

## Tests

```
cargo nextest run --locked -p nvdiag-contract -p nvdiag-core -p nvdiag-log -p nvdiag-testkit
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
