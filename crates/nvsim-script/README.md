# nvsim-script

The table that binds script function rows to their bodies, and the capabilities those bodies are given.

| Item | Purpose |
| --- | --- |
| `FunctionTable` | Joins the rows of `nvdata-script` to bodies by name or alias, checks every call against its row, and reports where rows, bodies and capabilities do not fit together |
| `Body` | The type of a body: `fn(&mut BodyCtx, &[Value]) -> Result<Value, CallError>` |
| `BodyCtx` | What a body is given: the log, the `Origin` of the call, and the capabilities that its row names |
| `capabilities` | One small trait for each capability: `Log`, `Ui` and `Sound`. `WITH_A_TRAIT` lists them. |
| `ScriptEvent` | What a script did for the player to see or to hear, as an event of the simulation |
| `Recording` | The recording fakes of all capabilities together, for the test of a body |
| `functions` | The bodies whose domain is scripting itself: one module per file of `src/functions/`, found by the build |

This crate never links Bevy and needs no GPU.

## Capabilities

A body reaches the outside only through its `BodyCtx`. Its row says in `needs` which capabilities that are, in the words of [nvdata-script](../nvdata-script#the-needs-and-effect-fields).

| Capability | A body can | The bridge |
| --- | --- | --- |
| `log` | Write a line for the developer. Every body has it, whether its row names it or not. | Comes with the program that runs scripts |
| `ui` | Show a message | `EventUi` writes a `ScriptEvent` into the event log |
| `sound` | Play a sound that ends by itself | `EventSound` does the same |

- **What is missing is found when the table is built.** `FunctionTable::new` is told what the program offers. A row with a body that needs more is a `NeedsNotOffered` in `problems()`. It does not count as built, and a call of it returns an error before the body runs.
- **A body gets what its row names and nothing else.** When it asks for more, it gets `CallError::NotNamed`, also where the capability is there. So a word that is missing in `needs` shows in the first test that calls the body through the table.
- **A script asks nothing of the engine.** The bridges write an event, with the script as its origin and in the order in which it happened, and the engine reads the event log. So a server without a window has the same bridges as the game.
- **What a body did before it failed stays done.** Nothing takes its events or its changes back, so a body checks its arguments first.
- That a message and a sound are each a form is a `[hypothesis]`. No row of the catalogue takes one yet.

Every capability is one file in `src/capabilities/`, with its trait, a null fake that does nothing, a recording fake and its one bridge. To add one: write the file, give `BodyCtx` a `with_…` and a way to ask for it, and add the word to `WITH_A_TRAIT`. The compiler asks for the word in `BodyCtx::has`. A method is added to a trait together with the first body that needs it and the spec that describes it.

The other words of `needs` have no trait yet. A row may name them, and only its body has to wait. The capabilities that change the game are functions of a domain. They get their trait here and its implementation in the crate of the domain.

## Rows that are not built

Most rows come from documentation and have no body. Such a row does not say `built = true`, and the table leaves it alone: it is no problem, and a call of it returns `CallError::NoBody`. `problems()` reports the two ways a row and its body can disagree: a row that says `built` and has no body, and a body for a row that does not say it. `is_built` is true only when both agree and the program offers what the row needs, and only then does a call run the body: a body for a row that does not say `built` is not run, and the call returns `CallError::NotBuilt`.

## State

The table, the capabilities and their bridges are real. The one body here is a synthetic example. The virtual machine that runs compiled scripts is not here yet; it will call `FunctionTable::call_opcode`. Then `ScriptEvent` joins the events of `nvsim-game`.

`cargo fmt` does not find the files of `src/functions/`, because only generated code declares them. Format one with `rustfmt --edition 2024 <file>`.

How to add a body: [docs/extension-points.md](../../docs/extension-points.md).
