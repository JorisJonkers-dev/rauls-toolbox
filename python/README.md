# raul-python

The library for Python: plugins, a load order and conflicts, for people who write tools for mods. In Python it is
`import rauls_toolbox`. [Its page](../docs/features/python-library.md) says how to build, install and use it.

It is a workspace of its own with its own lock file, so that the root has nothing of Python in its lock file and nobody
needs Python to build Raul. Without the feature `module` nothing of Python is compiled, and the tests of the Rust need none.

| Part | What it does |
| --- | --- |
| `src/loaded.rs` | Plugins in load order, read once, over the record table of `nvdata-records` |
| `src/record.rs` | One record with its fields, and the walk over many |
| `src/conflicts.rs` | What two plugins or two Mods both change |
| `src/folder.rs` | The plugins in a folder, and their order |
| `src/failure.rs` | What can go wrong; a panic becomes one of these too |
| `src/module.rs` | What Python sees, a thin cover of the parts above, over PyO3 |
| `rauls_toolbox.pyi` | The types and the help for an editor. `tests/test_types.py` compares them with the module |
| `examples/made-up-mods.rs` | Writes the made-up plugins that the page and the tests read |
| `check.py` | Builds the module, installs it into `target/` and runs `tests/` |

To test everything:

```sh
cargo nextest run --manifest-path python/Cargo.toml   # the Rust alone
cd python && mise exec -- python check.py             # the module in Python
```
