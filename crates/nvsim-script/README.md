# nvsim-script

The table that binds script function rows to their bodies, and the host those bodies run against.

| Item | Purpose |
| --- | --- |
| `FunctionTable` | Joins the rows of `nvdata-script` to bodies by name, checks every call against its row, and reports a row without a body and a body without a row |
| `Body` | The type of a body: `fn(&mut dyn Host, &[Value]) -> Result<Value, CallError>` |
| `Host` | What a body may ask of the outside. The engine passes its own; headless runs use `RecordingHost`. |
| `extension::<T>` | Asks the host for a part that only some bodies know, by its type |
| `functions` | The bodies whose domain is scripting itself: one module per file of `src/functions/`, found by the build |

This crate never links Bevy and needs no GPU.

## The host-trait pattern

Every `nvsim` crate owns a small trait for what it needs from the outside, and whoever runs it implements the trait. The simulation never reaches for a global, a window or the engine. A method is added to `Host` together with the first body that needs it and the spec that describes it.

## State

The table and the host are real. The one body here is a synthetic example. The virtual machine that runs compiled scripts is not here yet; it will call `FunctionTable::call_opcode`.

`cargo fmt` does not find the files of `src/functions/`, because only generated code declares them. Format one with `rustfmt --edition 2024 <file>`.

How to add a body: [docs/extension-points.md](../../docs/extension-points.md).
