# nvsim-script

The table that binds script function rows to their bodies, and the host those bodies run against.

| Item | Purpose |
| --- | --- |
| `FunctionTable` | Joins the rows of `nvdata-script` to bodies by name or alias, checks every call against its row, and reports where rows and bodies disagree |
| `Body` | The type of a body: `fn(&mut dyn Host, &[Value]) -> Result<Value, CallError>` |
| `Host` | What a body may ask of the outside. The engine passes its own; headless runs use `RecordingHost`. |
| `extension::<T>` | Asks the host for a part that only some bodies know, by its type |
| `functions` | The bodies whose domain is scripting itself: one module per file of `src/functions/`, found by the build |

This crate never links Bevy and needs no GPU.

## The host-trait pattern

Every `nvsim` crate owns a small trait for what it needs from the outside, and whoever runs it implements the trait. The simulation never reaches for a global, a window or the engine. A method is added to `Host` together with the first body that needs it and the spec that describes it.

## Rows that are not built

Most rows come from documentation and have no body. Such a row does not say `built = true`, and the table leaves it alone: it is no problem, and a call of it returns `CallError::NoBody`. `problems()` reports the two ways a row and its body can disagree: a row that says `built` and has no body, and a body for a row that does not say it. `is_built` is true only when both agree, and only then does a call run the body: a body for a row that does not say `built` is not run, and the call returns `CallError::NotBuilt`.

## State

The table and the host are real. The one body here is a synthetic example. The virtual machine that runs compiled scripts is not here yet; it will call `FunctionTable::call_opcode`.

`cargo fmt` does not find the files of `src/functions/`, because only generated code declares them. Format one with `rustfmt --edition 2024 <file>`.

How to add a body: [docs/extension-points.md](../../docs/extension-points.md).
