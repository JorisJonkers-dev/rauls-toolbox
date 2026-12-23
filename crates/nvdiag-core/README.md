# nvdiag-core

Rules over the documents of `nvdiag-contract`: verdicts, and the query language of the run log.

Role: `domain`. Pure functions: no file, no clock, no process. It depends on `nvdiag-contract` only.

| Module | Does |
| --- | --- |
| `benchmark` | `compare` a candidate `BenchmarkReport` with a baseline against a `Budget` (a relative regression limit per metric, and which way the metric gets better) and returns one `MetricVerdict` per budgeted metric: within, improved, regressed, missing or in another unit |
| `stability` | `classify` a `StabilityReport` as pass or fail, with every reason: crash, hang, too many errors, too many warnings |
| `bundle` | `check` a `BundleManifest` for entries that are not safe to unpack: empty or absolute paths, `..` segments and duplicate paths (`\` is read as a separator) |
| `query` | `LogQuery`: reads a query such as `level >= warn and has mod` and asks it about one `LogRecord`; a wrong query is refused with its position. `Path` names one key, `Moment` is a point in time |

A metric's value in a report is the mean of its samples.

## Fuzzing

`fuzz/` holds two targets, `log_query` and `log_line`, with their seeds. `cargo xtask fuzz replay` runs the seeds; it needs no nightly toolchain.
