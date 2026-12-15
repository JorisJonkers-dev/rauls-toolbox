# nvdiag-core

Verdict rules over the documents of `nvdiag-contract`.

Role: `domain`. Pure functions: no file, no clock, no process. It depends on `nvdiag-contract` only.

| Module | Does |
| --- | --- |
| `benchmark` | `compare` a candidate `BenchmarkReport` with a baseline against a `Budget` (a relative regression limit per metric, and which way the metric gets better) and returns one `MetricVerdict` per budgeted metric: within, improved, regressed, missing or in another unit |
| `stability` | `classify` a `StabilityReport` as pass or fail, with every reason: crash, hang, too many errors, too many warnings |
| `bundle` | `check` a `BundleManifest` for entries that are not safe to unpack: empty or absolute paths, `..` segments and duplicate paths (`\` is read as a separator) |

A metric's value in a report is the mean of its samples.
