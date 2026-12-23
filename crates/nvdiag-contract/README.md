# nvdiag-contract

Versioned documents of diagnostics: the benchmark report, the stability report, the support bundle manifest and the lines of the run log.

Role: `contract`. It defines and reads the documents; it opens no file and reads no clock, so times are text that the producer wrote. The engine may link this crate to write the documents on its event stream. The contract only grows.

| Module | Holds |
| --- | --- |
| `benchmark` | `BenchmarkReport`: run, scenario, engine and version, and a list of samples (metric, unit, value, start, duration) |
| `stability` | `StabilityReport`: run, scenario, duration, outcome (`clean_exit`, `crash`, `hang`), counts of warnings and errors, an optional crash summary |
| `bundle` | `BundleManifest`: bundle id, creation time and entries (relative path, kind, SHA-256 digest) |
| `log` | `LogLine`: a `LogHeader`, a `LogRecord` with typed values, or a `LateMark` before records that were kept back. `LogLine::parse` reads one line and says why it is not one |
| `document` | Reading a versioned JSON document: the version is checked before the rest is parsed |

## Schemas

The JSON schemas live in `crates/nvdiag-contract/schemas/` and are generated from the types. The test `tests/schemas.rs` fails when a committed schema is stale, and reads every document in `examples/` against its schema. Rewrite the schemas with:

```sh
UPDATE_SCHEMAS=1 cargo nextest run -p nvdiag-contract --test schemas
```

## Versions

A run log carries its version as `log_schema` in the header line, and readers take versions 1 and 2. Every other document carries an integer `schema_version`, checked with `nvbase-schema`: a reader accepts the version it was built for and the one before it, and refuses anything else.
