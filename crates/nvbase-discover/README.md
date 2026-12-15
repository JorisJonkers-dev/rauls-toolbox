# nvbase-discover

Build-script helpers that find entries as files, so that nobody keeps a list by hand.

| Function | Gives |
| --- | --- |
| `data_files(dir, extension, const_name)` | Code that embeds every data file of a folder as `(stem, text)` |
| `modules(dir, function, target_type)` | Code that declares every Rust file of a folder as a module and calls one function of each |

Both sort by file name and return the paths to watch. `Generated::emit` writes the code to
`OUT_DIR` and prints the `cargo::rerun-if-changed` lines.

Use it from `build.rs` only, as a build dependency. The guide is
[docs/extension-points.md](../../docs/extension-points.md).

A file's stem is its id: lower case letters, digits and `_`. Any other name fails the build.

`cargo fmt` does not find modules that are declared only in generated code. Format them with
`rustfmt --edition 2024 <file>` (see the guide).
