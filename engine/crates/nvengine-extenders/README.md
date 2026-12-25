# nvengine-extenders

Script function bodies that need the client, and the plugin that builds the function table of the running engine.

The documented functions of a script extender are more rows of the one catalogue (`nvdata-script`). A body that is pure simulation lives in the `nvsim` crate of its domain. A body that needs the client (UI, input, sound, rendering) lives here, in `src/functions/<group>.rs`. The engine never loads a DLL.

A body gets the capabilities that its row names in `needs`, and nothing else of the engine. What it shows or plays is an event of the simulation, which the engine reads like any other ([nvsim-script](../../../crates/nvsim-script#capabilities)).

| Item | Purpose |
| --- | --- |
| `ExtenderPlugins` | The one plugin group of this crate; `nvengine-app` lists it |
| `ScriptFunctions` | Resource: the table with every body bound |
| `BindingProblems` | Resource: rows and bodies that did not match, and rows that need a capability which the engine does not offer. Empty in a correct build. |
| `build_table` | The complete table: catalogue, simulation bodies, then client bodies |

## State

The mechanism is real and tested from the engine's own plugin list (`nvengine-systest`). The one body is synthetic. No extender function is implemented yet: each arrives as a row with a public source and a body, through the `add-script-function` skill.

`cargo fmt` does not find the files of `src/functions/`. Format one with `rustfmt --edition 2024 <file>`.

Guide: [docs/extension-points.md](../../../docs/extension-points.md).
